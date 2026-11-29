//! The asset-provider seam: [`AssetProvider`] (a catalogue of assets in somebody else's layout:
//! an art pack, a packed set of files the game handed over), [`AssetKind`], [`AssetDescriptor`],
//! [`AssetQuery`], and [`MemoryAssetProvider`] (bytes the game handed in).
//!
//! As in .NET, KEYS ARE NAMESPACED: `"<providerId>:<provider-relative identifier>"`, matched
//! ignoring case; a provider id may not contain a colon. The core describes and dispatches; the
//! provider holds or transforms the bytes. NOTHING HERE FETCHES: a provider answers from bytes it
//! already has (the game downloaded them with its generated client, or packed them into the
//! frontend).

use crate::error::EngineError;

/// What kind of asset a descriptor names (.NET `GameAssetKind`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AssetKind {
    /// Not known.
    #[default]
    Unknown,
    /// A picture (PNG, JPEG).
    Image,
    /// A picture with an atlas (frames by name).
    SpriteAtlas,
    /// A sound or a piece of music.
    Audio,
    /// A font.
    Font,
    /// Vector art (SVG).
    Vector,
    /// A Tiled map (TMX) or tile set (TSX).
    TiledMap,
    /// A 3D model.
    Model3D,
    /// A document (text, JSON, ...).
    Document,
    /// An archive.
    Archive,
    /// Anything else.
    Other,
}

impl AssetKind {
    /// Every kind, in the .NET order.
    pub const ALL: [AssetKind; 11] = [
        AssetKind::Unknown,
        AssetKind::Image,
        AssetKind::SpriteAtlas,
        AssetKind::Audio,
        AssetKind::Font,
        AssetKind::Vector,
        AssetKind::TiledMap,
        AssetKind::Model3D,
        AssetKind::Document,
        AssetKind::Archive,
        AssetKind::Other,
    ];

    /// The .NET name.
    pub fn name(self) -> &'static str {
        match self {
            AssetKind::Unknown => "Unknown",
            AssetKind::Image => "Image",
            AssetKind::SpriteAtlas => "SpriteAtlas",
            AssetKind::Audio => "Audio",
            AssetKind::Font => "Font",
            AssetKind::Vector => "Vector",
            AssetKind::TiledMap => "TiledMap",
            AssetKind::Model3D => "Model3D",
            AssetKind::Document => "Document",
            AssetKind::Archive => "Archive",
            AssetKind::Other => "Other",
        }
    }

    /// The kind of a .NET name (ignoring case).
    pub fn from_name(name: &str) -> Option<AssetKind> {
        AssetKind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(name))
    }

    /// A guess from a file name's extension (`.png` -> Image, `.ogg` -> Audio, `.tmx` -> TiledMap,
    /// ...); `Unknown` when there is none to go by. Not in .NET.
    pub fn from_extension(path: &str) -> AssetKind {
        let ext = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
        match ext.as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => AssetKind::Image,
            "ogg" | "wav" | "mp3" | "flac" | "opus" => AssetKind::Audio,
            "ttf" | "otf" | "woff" | "woff2" => AssetKind::Font,
            "svg" => AssetKind::Vector,
            "tmx" | "tsx" => AssetKind::TiledMap,
            "gltf" | "glb" | "obj" | "fbx" => AssetKind::Model3D,
            "txt" | "json" | "xml" | "md" | "gts" => AssetKind::Document,
            "zip" => AssetKind::Archive,
            _ => AssetKind::Unknown,
        }
    }
}

/// What a provider says about one asset (.NET `GameAssetDescriptor`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetDescriptor {
    /// The provider's id.
    pub provider_id: String,
    /// The full key, `"<providerId>:<identifier>"`.
    pub key: String,
    /// The kind.
    pub kind: AssetKind,
    /// A display name.
    pub name: String,
    /// The pack (collection) it belongs to, when the provider has packs.
    pub pack: Option<String>,
    /// Its path inside the provider's layout.
    pub path: Option<String>,
    /// Its size in bytes, when known.
    pub size_bytes: Option<u64>,
    /// Free-form properties, in order.
    pub properties: Vec<(String, String)>,
}

impl AssetDescriptor {
    /// A property's value.
    pub fn property(&self, name: &str) -> Option<&str> {
        self.properties.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

/// A filter for a describe call (.NET `GameAssetQuery`); every field set must match.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetQuery {
    /// Only this kind.
    pub kind: Option<AssetKind>,
    /// Only this provider (ignoring case).
    pub provider_id: Option<String>,
    /// Only keys starting with this (ignoring case).
    pub key_prefix: Option<String>,
    /// Only names containing this (ignoring case).
    pub name_contains: Option<String>,
    /// Only this pack (ignoring case).
    pub pack: Option<String>,
}

impl AssetQuery {
    /// Whether a descriptor matches.
    pub fn matches(&self, d: &AssetDescriptor) -> bool {
        self.kind.is_none_or(|k| k == d.kind)
            && self.provider_id.as_ref().is_none_or(|p| p.eq_ignore_ascii_case(&d.provider_id))
            && self.key_prefix.as_ref().is_none_or(|p| d.key.to_lowercase().starts_with(&p.to_lowercase()))
            && self.name_contains.as_ref().is_none_or(|n| d.name.to_lowercase().contains(&n.to_lowercase()))
            && self.pack.as_ref().is_none_or(|p| d.pack.as_ref().is_some_and(|dp| dp.eq_ignore_ascii_case(p)))
    }
}

/// A catalogue of assets (.NET `IGameAssetProvider`). A game, or a later add-on, implements it.
/// The registry gates on [`AssetProvider::supported_kinds`].
pub trait AssetProvider {
    /// The provider's id: the namespace of its keys (no colon).
    fn provider_id(&self) -> &str;

    /// The kinds it can hand out.
    fn supported_kinds(&self) -> Vec<AssetKind>;

    /// Every asset it holds that matches the query (all of them for `None`).
    fn describe(&self, query: Option<&AssetQuery>) -> Vec<AssetDescriptor>;

    /// One asset by its full key (ignoring case). The default searches [`AssetProvider::describe`].
    fn try_describe(&self, key: &str) -> Option<AssetDescriptor> {
        self.describe(None).into_iter().find(|d| d.key.eq_ignore_ascii_case(key))
    }

    /// The asset's bytes (.NET `OpenRaw`).
    fn open_raw(&self, descriptor: &AssetDescriptor) -> Result<Vec<u8>, EngineError>;
}

/// A provider over bytes the game hands in: the plainest provider, and the shape a game uses for
/// files it downloaded or packed. Not in .NET.
#[derive(Clone, Debug, Default)]
pub struct MemoryAssetProvider {
    id: String,
    entries: Vec<(AssetDescriptor, Vec<u8>)>,
}

impl MemoryAssetProvider {
    /// An empty provider with an id (refused when empty or holding a colon).
    pub fn new(id: &str) -> Result<MemoryAssetProvider, EngineError> {
        check_provider_id(id)?;
        Ok(MemoryAssetProvider { id: id.to_string(), entries: Vec::new() })
    }

    /// Adds (or replaces) an asset at a path; the kind is guessed from the extension when
    /// `kind` is `None`. Returns its full key.
    pub fn add(&mut self, path: &str, kind: Option<AssetKind>, bytes: Vec<u8>) -> String {
        let key = format!("{}:{path}", self.id);
        let name = path.rsplit('/').next().unwrap_or(path).to_string();
        let descriptor = AssetDescriptor {
            provider_id: self.id.clone(),
            key: key.clone(),
            kind: kind.unwrap_or_else(|| AssetKind::from_extension(path)),
            name,
            pack: None,
            path: Some(path.to_string()),
            size_bytes: Some(bytes.len() as u64),
            properties: Vec::new(),
        };
        self.add_described(descriptor, bytes);
        key
    }

    /// Adds (or replaces, by key ignoring case) an asset with a descriptor of the caller's (its
    /// provider id is set to this provider's).
    pub fn add_described(&mut self, mut descriptor: AssetDescriptor, bytes: Vec<u8>) {
        descriptor.provider_id = self.id.clone();
        self.entries.retain(|(d, _)| !d.key.eq_ignore_ascii_case(&descriptor.key));
        self.entries.push((descriptor, bytes));
    }

    /// Removes an asset by full key; whether it was there.
    pub fn remove(&mut self, key: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|(d, _)| !d.key.eq_ignore_ascii_case(key));
        self.entries.len() != before
    }

    /// How many assets.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether it holds none.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl AssetProvider for MemoryAssetProvider {
    fn provider_id(&self) -> &str {
        &self.id
    }

    fn supported_kinds(&self) -> Vec<AssetKind> {
        AssetKind::ALL.to_vec()
    }

    fn describe(&self, query: Option<&AssetQuery>) -> Vec<AssetDescriptor> {
        self.entries.iter().map(|(d, _)| d).filter(|d| query.is_none_or(|q| q.matches(d))).cloned().collect()
    }

    fn open_raw(&self, descriptor: &AssetDescriptor) -> Result<Vec<u8>, EngineError> {
        self.entries
            .iter()
            .find(|(d, _)| d.key.eq_ignore_ascii_case(&descriptor.key))
            .map(|(_, b)| b.clone())
            .ok_or_else(|| EngineError::not_found(format!("the asset \"{}\"", descriptor.key)))
    }
}

/// Checks a provider id: not empty, no colon.
pub fn check_provider_id(id: &str) -> Result<(), EngineError> {
    if id.is_empty() {
        return Err(EngineError::invalid("an asset provider's id must not be empty"));
    }
    if id.contains(':') {
        return Err(EngineError::invalid(format!("an asset provider's id may not contain a colon: \"{id}\"")));
    }
    Ok(())
}

/// The provider id of a namespaced key (`"pack:ui/button"` -> `"pack"`).
pub fn provider_id_of(key: &str) -> Option<&str> {
    key.split_once(':').map(|(p, _)| p).filter(|p| !p.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_by_name_and_extension() {
        for k in AssetKind::ALL {
            assert_eq!(AssetKind::from_name(k.name()), Some(k));
        }
        assert_eq!(AssetKind::from_name("spriteatlas"), Some(AssetKind::SpriteAtlas));
        assert_eq!(AssetKind::from_name("nope"), None);
        assert_eq!(AssetKind::from_extension("a/b/ship.PNG"), AssetKind::Image);
        assert_eq!(AssetKind::from_extension("level.tmx"), AssetKind::TiledMap);
        assert_eq!(AssetKind::from_extension("x.ogg"), AssetKind::Audio);
        assert_eq!(AssetKind::from_extension("noext"), AssetKind::Unknown);
    }

    #[test]
    fn ids_and_keys() {
        assert!(check_provider_id("").is_err());
        assert!(check_provider_id("a:b").is_err());
        assert!(check_provider_id("pack").is_ok());
        assert_eq!(provider_id_of("pack:ui/button"), Some("pack"));
        assert_eq!(provider_id_of("nocolon"), None);
        assert_eq!(provider_id_of(":x"), None);
    }

    #[test]
    fn a_memory_provider_holds_bytes() {
        let mut p = MemoryAssetProvider::new("game").unwrap();
        assert!(p.is_empty());
        let key = p.add("ui/button.png", None, vec![1, 2, 3]);
        assert_eq!(key, "game:ui/button.png");
        p.add("music/title.ogg", Some(AssetKind::Audio), vec![4]);
        assert_eq!(p.len(), 2);
        let d = p.try_describe("GAME:UI/BUTTON.PNG").unwrap();
        assert_eq!((d.kind, d.name.as_str(), d.size_bytes), (AssetKind::Image, "button.png", Some(3)));
        assert_eq!(p.open_raw(&d).unwrap(), vec![1, 2, 3]);
        p.add("ui/button.png", None, vec![9]);
        assert_eq!(p.len(), 2, "replaced");
        let q = AssetQuery { kind: Some(AssetKind::Audio), ..Default::default() };
        assert_eq!(p.describe(Some(&q)).len(), 1);
        assert!(p.remove("game:music/title.ogg"));
        assert!(!p.remove("game:music/title.ogg"));
        assert!(p.open_raw(&AssetDescriptor { key: "game:x".into(), ..Default::default() }).is_err());
        assert!(MemoryAssetProvider::new("a:b").is_err());
    }

    #[test]
    fn queries_match_every_field_set() {
        let d = AssetDescriptor {
            provider_id: "Pack".into(),
            key: "Pack:ui/Ship.png".into(),
            kind: AssetKind::Image,
            name: "Ship".into(),
            pack: Some("space".into()),
            properties: vec![("frames".into(), "4".into())],
            ..Default::default()
        };
        assert_eq!(d.property("frames"), Some("4"));
        assert_eq!(d.property("x"), None);
        assert!(AssetQuery::default().matches(&d));
        assert!(AssetQuery { provider_id: Some("pack".into()), key_prefix: Some("pack:UI/".into()), ..Default::default() }.matches(&d));
        assert!(AssetQuery { name_contains: Some("hip".into()), pack: Some("SPACE".into()), ..Default::default() }.matches(&d));
        assert!(!AssetQuery { kind: Some(AssetKind::Audio), ..Default::default() }.matches(&d));
        assert!(!AssetQuery { pack: Some("other".into()), ..Default::default() }.matches(&d));
    }
}
