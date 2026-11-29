//! The artwork catalog (.NET `AssetCatalog`, `AssetEntry`), read from `catalog.json`.
//!
//! The catalog lists every bundled file - playing cards, tarot cards, backs, dice, symbols and
//! sounds - by KEY: its path inside the artwork (`"playing/traditional/AS.svg"`,
//! `"sounds/card-shuffle.ogg"`), with its friendly name, category, source, licence and hashes.
//! The crate asks for cards by these keys; the bytes are fetched by the game (the crate never
//! fetches) from the backend's file source, which serves each file under its key.
//!
//! `catalog.json` is a JSON array of objects with the members `Key`, `Name`, `Category`,
//! `Source`, `License`, `Sha256` and `SourceSha256` (all strings; other members are ignored).
//! Keys are case-sensitive and unique.

mod fit;

pub use fit::{
    bundled_fit, fit_for_svg, natural_source, svg_states_size, ArtworkFit, NATURAL_SOURCE_PREFIXES,
};

use crate::error::{CardsError, CardsResult};
use codebrix_gameengine::json::{self, JsonValue};
use std::collections::HashMap;

/// The category of the playing cards.
pub const CATEGORY_PLAYING: &str = "playing";
/// The category of the tarot cards.
pub const CATEGORY_TAROT: &str = "tarot";
/// The category of the card backs.
pub const CATEGORY_BACKS: &str = "backs";
/// The category of the dice shapes and faces.
pub const CATEGORY_DICE: &str = "dice";
/// The category of the symbols.
pub const CATEGORY_SYMBOLS: &str = "symbols";
/// The category of the sound effects.
pub const CATEGORY_SOUNDS: &str = "sounds";

/// The kind of file an entry is, by its key's extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    /// An SVG drawing (`.svg`).
    Svg,
    /// An Ogg/Vorbis sound (`.ogg`).
    Sound,
    /// Anything else.
    Other,
}

/// One catalogued file and its provenance (.NET `AssetEntry`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AssetEntry {
    /// The key: the file's path inside the artwork, with its category folder and extension.
    pub key: String,
    /// A readable name.
    pub name: String,
    /// The top-level category (`"playing"`, `"tarot"`, `"backs"`, `"dice"`, `"symbols"`,
    /// `"sounds"`).
    pub category: String,
    /// The original source address or bundle path.
    pub source: String,
    /// The licence identifier (`"CC0-1.0"`, `"MIT"`, `"Public-Domain"`).
    pub license: String,
    /// SHA-256 of the bytes as bundled (64 lowercase hex digits).
    pub sha256: String,
    /// SHA-256 of the original before conversion.
    pub source_sha256: String,
}

impl AssetEntry {
    /// The kind of file, by extension.
    pub fn kind(&self) -> AssetKind {
        if self.key.ends_with(".svg") {
            AssetKind::Svg
        } else if self.key.ends_with(".ogg") {
            AssetKind::Sound
        } else {
            AssetKind::Other
        }
    }

    /// The name the artwork's file source serves the file under: the key itself.
    pub fn file_name(&self) -> &str {
        &self.key
    }

    /// How the renderer fits this artwork ([`bundled_fit`]): the symbol files that state no size
    /// need [`ArtworkFit::NaturalSource`].
    pub fn fit(&self) -> ArtworkFit {
        bundled_fit(&self.key)
    }

    /// The second folder of the key (`"traditional"` for `"playing/traditional/AS.svg"`,
    /// `"kenney"` for a Kenney symbol), when the key has one.
    pub fn group(&self) -> Option<&str> {
        let mut parts = self.key.split('/');
        parts.next()?;
        let group = parts.next()?;
        parts.next().map(|_| group)
    }
}

/// The artwork catalog: entries in file order, looked up by key (.NET `AssetCatalog`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AssetCatalog {
    entries: Vec<AssetEntry>,
    index: HashMap<String, usize>,
}

impl AssetCatalog {
    /// Reads `catalog.json` text. Refused (with nothing read) when it is not a JSON array of
    /// entry objects, an entry lacks a member or has a blank key, a hash is not 64 hex digits, or
    /// a key repeats.
    pub fn from_json(text: &str) -> CardsResult<AssetCatalog> {
        let document =
            json::parse(text).map_err(|e| CardsError::format("catalog.json", e.to_string()))?;
        let items = document
            .as_array()
            .ok_or_else(|| CardsError::format("catalog.json", "the catalog is not a JSON array"))?;
        let mut entries = Vec::with_capacity(items.len());
        for (i, item) in items.iter().enumerate() {
            entries.push(entry_from_json(item, i)?);
        }

        AssetCatalog::from_entries(entries)
    }

    /// A catalog from entries (for tests and for a game's own catalog). Refused when a key is
    /// blank or repeats, or a hash is malformed.
    pub fn from_entries(entries: Vec<AssetEntry>) -> CardsResult<AssetCatalog> {
        let mut index = HashMap::with_capacity(entries.len());
        for (i, e) in entries.iter().enumerate() {
            if e.key.trim().is_empty() {
                return Err(CardsError::format(
                    "catalog.json",
                    format!("entry {i} has a blank key"),
                ));
            }

            for (what, hash) in [("Sha256", &e.sha256), ("SourceSha256", &e.source_sha256)] {
                if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(CardsError::format(
                        "catalog.json",
                        format!("entry '{}' has a {what} that is not 64 hex digits", e.key),
                    ));
                }
            }

            if index.insert(e.key.clone(), i).is_some() {
                return Err(CardsError::format(
                    "catalog.json",
                    format!("the key '{}' appears twice", e.key),
                ));
            }
        }

        Ok(AssetCatalog { entries, index })
    }

    /// Every entry, in the catalog's order (the bundled catalog is sorted by key).
    pub fn all(&self) -> &[AssetEntry] {
        &self.entries
    }

    /// The number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the catalog is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry with this key (case-sensitive).
    pub fn get(&self, key: &str) -> Option<&AssetEntry> {
        self.index.get(key).map(|&i| &self.entries[i])
    }

    /// The entry with this key, or a [`CardsError::NotFound`] naming it.
    pub fn require(&self, key: &str) -> CardsResult<&AssetEntry> {
        self.get(key)
            .ok_or_else(|| CardsError::not_found(format!("no CardsAndDice asset named '{key}'")))
    }

    /// Whether an entry has this key.
    pub fn contains(&self, key: &str) -> bool {
        self.index.contains_key(key)
    }

    /// The entries whose key or name contains `query`, ignoring case (.NET `Search`).
    pub fn search<'a>(&'a self, query: &str) -> impl Iterator<Item = &'a AssetEntry> + 'a {
        let query = query.to_lowercase();
        self.entries.iter().filter(move |e| {
            e.key.to_lowercase().contains(&query) || e.name.to_lowercase().contains(&query)
        })
    }

    /// The entries of one category, in catalog order.
    pub fn in_category<'a>(
        &'a self,
        category: &'a str,
    ) -> impl Iterator<Item = &'a AssetEntry> + 'a {
        self.entries.iter().filter(move |e| e.category == category)
    }

    /// The categories present, in order of first appearance.
    pub fn categories(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for e in &self.entries {
            if !out.contains(&e.category.as_str()) {
                out.push(&e.category);
            }
        }

        out
    }

    /// The keys of the entries under a folder (`"playing/simple/"`, `"symbols/kenney/"`).
    pub fn keys_under<'a>(&'a self, folder: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.entries
            .iter()
            .filter(move |e| e.key.starts_with(folder))
            .map(|e| e.key.as_str())
    }

    /// The card backs' keys.
    pub fn back_keys(&self) -> Vec<&str> {
        self.in_category(CATEGORY_BACKS)
            .map(|e| e.key.as_str())
            .collect()
    }

    /// The tarot cards' keys, in catalog order.
    pub fn tarot_keys(&self) -> Vec<&str> {
        self.in_category(CATEGORY_TAROT)
            .map(|e| e.key.as_str())
            .collect()
    }

    /// The sound effects' keys.
    pub fn sound_keys(&self) -> Vec<&str> {
        self.in_category(CATEGORY_SOUNDS)
            .map(|e| e.key.as_str())
            .collect()
    }

    /// The SVG keys that need [`ArtworkFit::NaturalSource`] (the data the renderer needs for the
    /// fit rule).
    pub fn natural_source_keys(&self) -> Vec<&str> {
        self.entries
            .iter()
            .filter(|e| e.kind() == AssetKind::Svg && e.fit() == ArtworkFit::NaturalSource)
            .map(|e| e.key.as_str())
            .collect()
    }
}

fn entry_from_json(item: &JsonValue, i: usize) -> CardsResult<AssetEntry> {
    if !matches!(item, JsonValue::Object(_)) {
        return Err(CardsError::format(
            "catalog.json",
            format!("entry {i} is not an object"),
        ));
    }

    let field = |name: &str| -> CardsResult<String> {
        item.get(name)
            .and_then(JsonValue::as_str)
            .map(str::to_string)
            .ok_or_else(|| {
                CardsError::format(
                    "catalog.json",
                    format!("entry {i} has no string member '{name}'"),
                )
            })
    };

    Ok(AssetEntry {
        key: field("Key")?,
        name: field("Name")?,
        category: field("Category")?,
        source: field("Source")?,
        license: field("License")?,
        sha256: field("Sha256")?,
        source_sha256: field("SourceSha256")?,
    })
}

/// The key of a die's shape artwork: `"dice/d<n>.svg"` for the bundled shapes (4, 6, 8, 10, 12
/// and 20 sides), else the generic `"dice/numbered.svg"` (the .NET rule).
pub fn die_shape_key(face_count: usize) -> String {
    match face_count {
        4 | 6 | 8 | 10 | 12 | 20 => format!("dice/d{face_count}.svg"),
        _ => "dice/numbered.svg".to_string(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An excerpt in the real catalog's shape (written for these tests; hashes made up).
    pub(crate) const EXCERPT: &str = r#"[
  {
    "Key": "backs/royal.svg",
    "Name": "Royal",
    "Category": "backs",
    "Source": "Original back; tools/generate.py",
    "License": "MIT",
    "Sha256": "1111111111111111111111111111111111111111111111111111111111111111",
    "SourceSha256": "2222222222222222222222222222222222222222222222222222222222222222"
  },
  {
    "Key": "dice/d6.svg",
    "Name": "D6",
    "Category": "dice",
    "Source": "Original die",
    "License": "MIT",
    "Sha256": "3333333333333333333333333333333333333333333333333333333333333333",
    "SourceSha256": "3333333333333333333333333333333333333333333333333333333333333333"
  },
  {
    "Key": "dice/pips/1.svg",
    "Name": "1",
    "Category": "dice",
    "Source": "Original pips",
    "License": "MIT",
    "Sha256": "4444444444444444444444444444444444444444444444444444444444444444",
    "SourceSha256": "4444444444444444444444444444444444444444444444444444444444444444"
  },
  {
    "Key": "playing/traditional/AS.svg",
    "Name": "AS",
    "Category": "playing",
    "Source": "https://example.org/cards | bundle/AS.svg",
    "License": "CC0-1.0",
    "Sha256": "5555555555555555555555555555555555555555555555555555555555555555",
    "SourceSha256": "6666666666666666666666666666666666666666666666666666666666666666",
    "Extra": [1, 2]
  },
  {
    "Key": "sounds/card-shuffle.ogg",
    "Name": "Card Shuffle",
    "Category": "sounds",
    "Source": "Sound pack édition",
    "License": "CC0-1.0",
    "Sha256": "7777777777777777777777777777777777777777777777777777777777777777",
    "SourceSha256": "7777777777777777777777777777777777777777777777777777777777777777"
  },
  {
    "Key": "symbols/info/ages.svg",
    "Name": "Ages",
    "Category": "symbols",
    "Source": "Kenney pack",
    "License": "CC0-1.0",
    "Sha256": "8888888888888888888888888888888888888888888888888888888888888888",
    "SourceSha256": "8888888888888888888888888888888888888888888888888888888888888888"
  },
  {
    "Key": "symbols/kenney/tag_1.svg",
    "Name": "Tag 1",
    "Category": "symbols",
    "Source": "Kenney pack",
    "License": "CC0-1.0",
    "Sha256": "9999999999999999999999999999999999999999999999999999999999999999",
    "SourceSha256": "9999999999999999999999999999999999999999999999999999999999999999"
  },
  {
    "Key": "symbols/original/sun.svg",
    "Name": "Sun",
    "Category": "symbols",
    "Source": "Original",
    "License": "MIT",
    "Sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "SourceSha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  },
  {
    "Key": "tarot/cups01.svg",
    "Name": "Cups01",
    "Category": "tarot",
    "Source": "https://example.org/Cups01.jpg",
    "License": "Public-Domain",
    "Sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    "SourceSha256": "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
  }
]"#;

    #[test]
    fn the_excerpt_reads_into_typed_entries() {
        let catalog = AssetCatalog::from_json(EXCERPT).unwrap();
        assert_eq!(catalog.len(), 9);
        let ace = catalog.get("playing/traditional/AS.svg").unwrap();
        assert_eq!(ace.name, "AS");
        assert_eq!(ace.category, CATEGORY_PLAYING);
        assert_eq!(ace.license, "CC0-1.0");
        assert_eq!(ace.kind(), AssetKind::Svg);
        assert_eq!(ace.group(), Some("traditional"));
        assert_eq!(ace.file_name(), "playing/traditional/AS.svg");
        assert_eq!(catalog.get("backs/royal.svg").unwrap().group(), None);
        let sound = catalog.require("sounds/card-shuffle.ogg").unwrap();
        assert_eq!(sound.kind(), AssetKind::Sound);
        assert_eq!(sound.source, "Sound pack édition");
        assert!(
            catalog.get("Playing/traditional/AS.svg").is_none(),
            "keys are case-sensitive"
        );
        assert!(matches!(
            catalog.require("nope.svg"),
            Err(CardsError::NotFound(_))
        ));
    }

    #[test]
    fn lookups_by_category_folder_and_search() {
        let catalog = AssetCatalog::from_json(EXCERPT).unwrap();
        assert_eq!(
            catalog.categories(),
            vec!["backs", "dice", "playing", "sounds", "symbols", "tarot"]
        );
        assert_eq!(catalog.back_keys(), vec!["backs/royal.svg"]);
        assert_eq!(catalog.tarot_keys(), vec!["tarot/cups01.svg"]);
        assert_eq!(catalog.sound_keys(), vec!["sounds/card-shuffle.ogg"]);
        assert_eq!(catalog.in_category(CATEGORY_SYMBOLS).count(), 3);
        assert_eq!(
            catalog.keys_under("dice/pips/").collect::<Vec<_>>(),
            vec!["dice/pips/1.svg"]
        );
        let found: Vec<&str> = catalog.search("SUN").map(|e| e.key.as_str()).collect();
        assert_eq!(found, vec!["symbols/original/sun.svg"]);
        assert_eq!(
            catalog.search("card").count(),
            1,
            "matches the name 'Card Shuffle'"
        );
        assert_eq!(catalog.search("").count(), 9);
    }

    #[test]
    fn the_symbols_without_a_size_are_listed_for_the_renderer() {
        let catalog = AssetCatalog::from_json(EXCERPT).unwrap();
        assert_eq!(
            catalog.natural_source_keys(),
            vec!["symbols/info/ages.svg", "symbols/kenney/tag_1.svg"]
        );
        assert_eq!(
            catalog.get("symbols/original/sun.svg").unwrap().fit(),
            ArtworkFit::Document
        );
    }

    #[test]
    fn malformed_catalogs_are_refused() {
        assert!(AssetCatalog::from_json("{}").is_err());
        assert!(AssetCatalog::from_json("[1]").is_err());
        assert!(AssetCatalog::from_json("[{\"Key\": \"a.svg\"}]").is_err());
        let one = |key: &str, sha: &str| {
            format!(
                r#"{{"Key":"{key}","Name":"n","Category":"c","Source":"s","License":"MIT","Sha256":"{sha}","SourceSha256":"{}"}}"#,
                "0".repeat(64)
            )
        };
        let good = "0".repeat(64);
        assert!(AssetCatalog::from_json(&format!("[{}]", one("a.svg", &good))).is_ok());
        assert!(AssetCatalog::from_json(&format!("[{}]", one("a.svg", "abc"))).is_err());
        assert!(AssetCatalog::from_json(&format!("[{}]", one(" ", &good))).is_err());
        let twice = format!("[{},{}]", one("a.svg", &good), one("a.svg", &good));
        let err = AssetCatalog::from_json(&twice).unwrap_err().to_string();
        assert!(err.contains("appears twice"), "{err}");
        assert!(AssetCatalog::from_json("[").is_err());
        assert!(AssetCatalog::from_json("[]").unwrap().is_empty());
    }

    #[test]
    fn die_shapes_fall_back_to_the_numbered_shape() {
        assert_eq!(die_shape_key(6), "dice/d6.svg");
        assert_eq!(die_shape_key(20), "dice/d20.svg");
        assert_eq!(die_shape_key(7), "dice/numbered.svg");
        assert_eq!(die_shape_key(2), "dice/numbered.svg");
    }
}
