//! Assets: the asset-provider REGISTRY ([`AssetManager`], `engine.managers.assets` - the .NET
//! `Engine.Managers.AssetProviders`), the [`AssetProvider`] seam, the asynchronous
//! [`AssetLoader`] with progress, and the [`ImageDecoder`] seam.
//!
//! THE ENGINE NEVER FETCHES (plan 5.8). Assets are BYTES the game hands over: downloaded with its
//! generated client, or packed into the frontend. The loader is a state machine that tells the
//! game what to fetch next and counts progress for a loading screen; providers answer from bytes
//! they already hold; the decoder seam turns image bytes into pixels (the browser module passes
//! the canvas crate's decoder).
//!
//! ```
//! use codebrix_gameengine::assets::{AssetManager, MemoryAssetProvider};
//!
//! let mut pack = MemoryAssetProvider::new("ui").unwrap();
//! pack.add("buttons/start.png", None, vec![0x89, b'P', b'N', b'G']);
//! let mut assets = AssetManager::default();
//! assets.register(Box::new(pack)).unwrap();
//! assert_eq!(assets.open_raw("UI:buttons/start.png").unwrap().len(), 4);   // keys ignore case
//! let err = assets.open_raw("ui:buttons/strat.png").unwrap_err();
//! assert!(err.to_string().contains("Did you mean: 'ui:buttons/start.png'?"));
//! ```
//!
//! NOT KEPT from .NET: the `AssetsFile` packed-assets file (a storage format: the engine stores
//! nothing and never fetches), and the capability interfaces that materialise tilesheets, audio, fonts, Tiled maps
//! and models straight from a provider. Here a provider hands out BYTES ([`AssetManager::open_raw`]
//! / [`AssetManager::open_kind`]) and the game passes them on: images to the decoder seam
//! ([`decode_texture`]), sounds to the audio engine, a Tiled map to [`crate::tiled`] once the XML
//! reader is wired.

mod image;
mod loader;
mod provider;

pub use image::{decode_texture, DecodedPixels, ImageDecoder};
pub use loader::{AssetLoadEntry, AssetLoadEvent, AssetLoadState, AssetLoader, AssetRequest, LoadProgress, DEFAULT_MAX_IN_FLIGHT};
pub use provider::{check_provider_id, provider_id_of, AssetDescriptor, AssetKind, AssetProvider, AssetQuery, MemoryAssetProvider};

use std::fmt;

use crate::error::EngineError;

/// The asset providers of the engine (`Managers::assets`; the .NET `GameAssetProviderRegistry`,
/// also named [`AssetProviderRegistry`] here). Providers are kept in the order registered; a key
/// is dispatched by its provider-id prefix, ignoring case.
#[derive(Default)]
pub struct AssetManager {
    providers: Vec<Box<dyn AssetProvider>>,
}

/// The .NET name of the registry.
pub type AssetProviderRegistry = AssetManager;

impl fmt::Debug for AssetManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AssetManager").field("providers", &self.provider_ids()).finish()
    }
}

/// The .NET message for an asset the engine cannot hand out.
pub const UNSUPPORTED_ASSET_MESSAGE: &str = "This type of asset is not supported at this time.";

impl AssetManager {
    /// Registers a provider. A provider with the same id (ignoring case) is REPLACED and handed
    /// back; an id that is empty or holds a colon is refused.
    pub fn register(&mut self, provider: Box<dyn AssetProvider>) -> Result<Option<Box<dyn AssetProvider>>, EngineError> {
        check_provider_id(provider.provider_id())?;
        let old = self.providers.iter().position(|p| p.provider_id().eq_ignore_ascii_case(provider.provider_id())).map(|i| self.providers.remove(i));
        self.providers.push(provider);
        Ok(old)
    }

    /// Removes a provider by id (ignoring case) and hands it back.
    pub fn unregister(&mut self, provider_id: &str) -> Option<Box<dyn AssetProvider>> {
        let i = self.providers.iter().position(|p| p.provider_id().eq_ignore_ascii_case(provider_id))?;
        Some(self.providers.remove(i))
    }

    /// Removes every provider.
    pub fn clear(&mut self) {
        self.providers.clear();
    }

    /// The registered providers' ids, in order.
    pub fn provider_ids(&self) -> Vec<String> {
        self.providers.iter().map(|p| p.provider_id().to_string()).collect()
    }

    /// A provider by id (ignoring case).
    pub fn provider(&self, provider_id: &str) -> Option<&dyn AssetProvider> {
        self.providers.iter().find(|p| p.provider_id().eq_ignore_ascii_case(provider_id)).map(|p| p.as_ref())
    }

    /// The provider that owns a key (by its prefix; `None` for a key without one or an unknown
    /// prefix).
    pub fn try_find(&self, key: &str) -> Option<&dyn AssetProvider> {
        self.provider(provider_id_of(key)?)
    }

    /// One asset's descriptor.
    pub fn try_describe(&self, key: &str) -> Option<AssetDescriptor> {
        self.try_find(key)?.try_describe(key)
    }

    /// Every asset of every provider matching the query.
    pub fn describe(&self, query: Option<&AssetQuery>) -> Vec<AssetDescriptor> {
        self.providers.iter().flat_map(|p| p.describe(query)).collect()
    }

    /// An asset's bytes. A key no provider owns, or one its provider does not hold, is NotFound
    /// with up to three close keys named ("Did you mean: 'k1', 'k2'?").
    pub fn open_raw(&self, key: &str) -> Result<Vec<u8>, EngineError> {
        let (provider, descriptor) = self.find(key)?;
        provider.open_raw(&descriptor)
    }

    /// An asset's bytes, checked to be of a kind: Unsupported ([`UNSUPPORTED_ASSET_MESSAGE`])
    /// when the provider does not list the kind among its supported kinds or the asset is of
    /// another kind.
    pub fn open_kind(&self, key: &str, kind: AssetKind) -> Result<Vec<u8>, EngineError> {
        let (provider, descriptor) = self.find(key)?;
        if !provider.supported_kinds().contains(&kind) || descriptor.kind != kind {
            return Err(EngineError::Unsupported(format!(
                "{UNSUPPORTED_ASSET_MESSAGE} (\"{key}\" is {}, asked for as {})",
                descriptor.kind.name(),
                kind.name()
            )));
        }
        provider.open_raw(&descriptor)
    }

    fn find(&self, key: &str) -> Result<(&dyn AssetProvider, AssetDescriptor), EngineError> {
        let Some(provider) = self.try_find(key) else {
            let why = match provider_id_of(key) {
                Some(id) => format!("no asset provider is registered under \"{id}\" (key \"{key}\")"),
                None => format!("the key \"{key}\" names no provider (keys are \"<providerId>:<name>\")"),
            };
            return Err(EngineError::not_found(self.with_suggestions(why, key)));
        };
        match provider.try_describe(key) {
            Some(d) => Ok((provider, d)),
            None => Err(EngineError::not_found(self.with_suggestions(format!("the asset \"{key}\""), key))),
        }
    }

    /// Up to three close keys for a key that was not found (matched ignoring case on the whole
    /// key or on its last path segment).
    pub fn suggestions(&self, key: &str) -> Vec<String> {
        let wanted = key.to_lowercase();
        let wanted_last = last_segment(&wanted).to_string();
        let mut scored: Vec<(usize, String)> = self
            .describe(None)
            .into_iter()
            .filter_map(|d| {
                let k = d.key.to_lowercase();
                let whole = edit_distance(&wanted, &k);
                let last = edit_distance(&wanted_last, last_segment(&k));
                let score = whole.min(last);
                let limit = 2 + wanted_last.chars().count() / 5;
                (score <= limit).then_some((score, d.key))
            })
            .collect();
        scored.sort();
        scored.dedup_by(|a, b| a.1 == b.1);
        scored.into_iter().take(3).map(|(_, k)| k).collect()
    }

    fn with_suggestions(&self, message: String, key: &str) -> String {
        let s = self.suggestions(key);
        if s.is_empty() {
            message
        } else {
            let list: Vec<String> = s.iter().map(|k| format!("'{k}'")).collect();
            format!("{message}. Did you mean: {}?", list.join(", "))
        }
    }
}

fn last_segment(key: &str) -> &str {
    let after_colon = key.split_once(':').map_or(key, |(_, r)| r);
    after_colon.rsplit('/').next().unwrap_or(after_colon)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> AssetManager {
        let mut p = MemoryAssetProvider::new("pack").unwrap();
        p.add("ui/start.png", None, vec![1]);
        p.add("ui/quit.png", None, vec![2]);
        p.add("audio/laser.ogg", None, vec![3]);
        p.add("maps/level1.tmx", None, vec![4]);
        let mut m = AssetManager::default();
        assert!(m.register(Box::new(p)).unwrap().is_none());
        m
    }

    #[test]
    fn keys_dispatch_by_provider_ignoring_case() {
        let m = registry();
        assert_eq!(m.provider_ids(), vec!["pack".to_string()]);
        assert!(m.provider("PACK").is_some());
        assert!(m.try_find("Pack:ui/start.png").is_some());
        assert!(m.try_find("other:ui/start.png").is_none());
        assert!(m.try_find("nocolon").is_none());
        assert_eq!(m.open_raw("PACK:UI/START.PNG").unwrap(), vec![1]);
        assert_eq!(m.try_describe("pack:audio/laser.ogg").unwrap().kind, AssetKind::Audio);
        assert_eq!(m.describe(None).len(), 4);
        assert_eq!(m.describe(Some(&AssetQuery { kind: Some(AssetKind::Image), ..Default::default() })).len(), 2);
        assert!(format!("{m:?}").contains("pack"));
    }

    #[test]
    fn a_missing_key_names_its_closest_real_keys() {
        let m = registry();
        let e = m.open_raw("pack:ui/strat.png").unwrap_err();
        assert!(matches!(e, EngineError::NotFound(_)));
        assert!(e.to_string().contains("Did you mean: 'pack:ui/start.png'?"), "{e}");
        let e = m.open_raw("pack:wrong/folder/laser.ogg").unwrap_err().to_string();
        assert!(e.contains("'pack:audio/laser.ogg'"), "the right name in the wrong folder: {e}");
        let e = m.open_raw("nope:ui/quit.png").unwrap_err().to_string();
        assert!(e.contains("no asset provider is registered under \"nope\"") && e.contains("'pack:ui/quit.png'"), "{e}");
        let e = m.open_raw("zzzzzzzzzzzzzzzz").unwrap_err().to_string();
        assert!(!e.contains("Did you mean"), "nothing close: {e}");
        assert!(m.suggestions("pack:ui/xxxx.png").len() <= 3);
    }

    #[test]
    fn kinds_are_gated() {
        let m = registry();
        assert_eq!(m.open_kind("pack:maps/level1.tmx", AssetKind::TiledMap).unwrap(), vec![4]);
        let e = m.open_kind("pack:maps/level1.tmx", AssetKind::Image).unwrap_err();
        assert!(matches!(e, EngineError::Unsupported(_)));
        assert!(e.to_string().contains(UNSUPPORTED_ASSET_MESSAGE));
    }

    #[test]
    fn registering_the_same_id_replaces_and_hands_back() {
        let mut m = registry();
        let old = m.register(Box::new(MemoryAssetProvider::new("PACK").unwrap())).unwrap();
        assert_eq!(old.unwrap().describe(None).len(), 4);
        assert_eq!(m.describe(None).len(), 0);
        assert!(m.unregister("pack").is_some());
        assert!(m.unregister("pack").is_none());
        m.register(Box::new(MemoryAssetProvider::new("a").unwrap())).unwrap();
        m.clear();
        assert!(m.provider_ids().is_empty());
    }

    #[test]
    fn a_provider_with_a_bad_id_is_refused() {
        struct Bad;
        impl AssetProvider for Bad {
            fn provider_id(&self) -> &str {
                "a:b"
            }
            fn supported_kinds(&self) -> Vec<AssetKind> {
                vec![]
            }
            fn describe(&self, _: Option<&AssetQuery>) -> Vec<AssetDescriptor> {
                vec![]
            }
            fn open_raw(&self, _: &AssetDescriptor) -> Result<Vec<u8>, EngineError> {
                Err(EngineError::not_found("x"))
            }
        }
        assert!(AssetManager::default().register(Box::new(Bad)).is_err());
        assert!(Bad.try_describe("a:b:x").is_none());
    }

    #[test]
    fn edit_distances() {
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("", "abc"), 3);
        assert_eq!(edit_distance("same", "same"), 0);
        assert_eq!(last_segment("pack:a/b/c.png"), "c.png");
        assert_eq!(last_segment("plain"), "plain");
    }

    #[test]
    fn the_registry_round_trips_through_the_public_api() {
        let mut m = registry();
        m.register(Box::new(MemoryAssetProvider::new("second").unwrap())).unwrap();
        let ids = m.provider_ids();
        let mut fresh = AssetManager::default();
        for id in &ids {
            let p = m.unregister(id).unwrap();
            fresh.register(p).unwrap();
        }
        assert_eq!(fresh.provider_ids(), ids);
        assert_eq!(fresh.describe(None).len(), 4);
    }
}
