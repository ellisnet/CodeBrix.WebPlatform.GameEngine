//! The artwork's bytes, fetched with the GENERATED CLIENT of the backend's one file source
//! (`[assembly: WireFileSource(typeof(CardsAndDiceFileSource), ..)]`: `generated::file_sources::cards_and_dice`), by
//! CATALOG KEY - each file's name in the source is its key. The CardsAndDice crate never fetches: these helpers hand
//! it bytes.

use crate::generated::file_sources::cards_and_dice;

/// The catalog's file name in the source.
pub const CATALOG: &str = "catalog.json";

/// A file's bytes by its catalog key, or the error's message.
pub async fn bytes(key: String) -> Result<Vec<u8>, String> {
    cards_and_dice::bytes(&key).await.map_err(|e| format!("{key}: {}", e.message()))
}

/// The catalog's text.
pub async fn catalog_text() -> Result<String, String> {
    let bytes = bytes(CATALOG.to_string()).await?;
    String::from_utf8(bytes).map_err(|_| "catalog.json is not UTF-8 text".to_string())
}
