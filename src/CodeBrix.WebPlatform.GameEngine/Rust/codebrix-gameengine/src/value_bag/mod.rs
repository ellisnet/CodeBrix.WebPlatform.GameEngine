//! Value bags: [`TypedValueBag`] and [`ValueKey<T>`] - a typed, key-safe property bag for a
//! game's own per-object data (the .NET `TypedValueBag`). `Managers::values` is the engine's own
//! bag; other subsystems may carry one per object.
//!
//! Keys are typed, so a value is always read back as the type it was stored as:
//!
//! ```
//! use codebrix_gameengine::value_bag::{TypedValueBag, ValueKey};
//!
//! const HP: ValueKey<i32> = ValueKey::from_static("hp");
//! let mut bag = TypedValueBag::new();
//! bag.set(&HP, 10);
//! assert_eq!(bag.get(&HP, 0), 10);
//! ```
//!
//! SAVING (the engine has no save or load): the bag is never written anywhere by the engine. Everything in it
//! is readable ([`TypedValueBag::keys`], [`TypedValueBag::iter`], [`TypedValueBag::type_name_of`],
//! typed reads) and settable ([`TypedValueBag::set`] with a key made at run time from a saved
//! name), so a developer's own save can carry it.

use std::any::Any;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// A typed key of a [`TypedValueBag`] (the .NET `ValueKey<T>`): a name and, at compile time, the
/// type of the value stored under it.
pub struct ValueKey<T> {
    name: Cow<'static, str>,
    marker: PhantomData<fn() -> T>,
}

impl<T> ValueKey<T> {
    /// A key with a name known at compile time (usable in a `const`).
    pub const fn from_static(name: &'static str) -> ValueKey<T> {
        ValueKey { name: Cow::Borrowed(name), marker: PhantomData }
    }

    /// A key with a name made at run time (for example one read back from a developer's save).
    pub fn new(name: impl Into<String>) -> ValueKey<T> {
        ValueKey { name: Cow::Owned(name.into()), marker: PhantomData }
    }

    /// The key's name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl<T> Clone for ValueKey<T> {
    fn clone(&self) -> Self {
        ValueKey { name: self.name.clone(), marker: PhantomData }
    }
}

impl<T> fmt::Debug for ValueKey<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ValueKey<{}>({:?})", std::any::type_name::<T>(), self.name)
    }
}

impl<T> PartialEq for ValueKey<T> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<T> Eq for ValueKey<T> {}

impl<T> Hash for ValueKey<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

/// What a bag stores: any `Clone + Debug` value of a `'static` type.
trait BagValue: Any {
    fn clone_box(&self) -> Box<dyn BagValue>;
    fn debug_fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
    fn type_name(&self) -> &'static str;
}

impl<T: Any + Clone + fmt::Debug> BagValue for T {
    fn clone_box(&self) -> Box<dyn BagValue> {
        Box::new(self.clone())
    }

    fn debug_fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }

    fn type_name(&self) -> &'static str {
        std::any::type_name::<T>()
    }
}

struct Entry(Box<dyn BagValue>);

impl Entry {
    fn as_any(&self) -> &dyn Any {
        let value: &dyn BagValue = &*self.0;
        value
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        let value: &mut dyn BagValue = &mut *self.0;
        value
    }
}

impl Clone for Entry {
    fn clone(&self) -> Self {
        Entry(self.0.clone_box())
    }
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.debug_fmt(f)
    }
}

/// A typed, key-safe property bag (the .NET `TypedValueBag`). One value per NAME: setting a key
/// replaces whatever was stored under its name, whatever its type. Values must be
/// `Clone + Debug + 'static` (so that the bag can be cloned and shown). Names are kept sorted, so
/// [`keys`](Self::keys) and [`iter`](Self::iter) always give the same order.
#[derive(Debug, Default, Clone)]
pub struct TypedValueBag {
    values: BTreeMap<String, Entry>,
}

impl TypedValueBag {
    /// An empty bag.
    pub fn new() -> TypedValueBag {
        TypedValueBag::default()
    }

    /// Stores a value under the key's name (replacing any value of any type stored there).
    pub fn set<T: Any + Clone + fmt::Debug>(&mut self, key: &ValueKey<T>, value: T) {
        self.values.insert(key.name().to_string(), Entry(Box::new(value)));
    }

    /// The value under the key, or `default_value` when there is none or it has another type
    /// (the .NET `Get(key, defaultValue)`).
    pub fn get<T: Any + Clone>(&self, key: &ValueKey<T>, default_value: T) -> T {
        self.try_get(key).cloned().unwrap_or(default_value)
    }

    /// The value under the key, or `T::default()` (the .NET `Get(key)` with its default).
    pub fn get_or_default<T: Any + Clone + Default>(&self, key: &ValueKey<T>) -> T {
        self.try_get(key).cloned().unwrap_or_default()
    }

    /// The value under the key, when there is one of the key's type (the .NET `TryGet`).
    pub fn try_get<T: Any>(&self, key: &ValueKey<T>) -> Option<&T> {
        self.values.get(key.name()).and_then(|e| e.as_any().downcast_ref::<T>())
    }

    /// The value under the key for changing in place, when there is one of the key's type. Not
    /// in .NET.
    pub fn try_get_mut<T: Any>(&mut self, key: &ValueKey<T>) -> Option<&mut T> {
        self.values.get_mut(key.name()).and_then(|e| e.as_any_mut().downcast_mut::<T>())
    }

    /// Removes the value under the key when it has the key's type; true when one was removed
    /// (the .NET `Remove<T>`). A value of another type under the same name stays.
    pub fn remove<T: Any>(&mut self, key: &ValueKey<T>) -> bool {
        if self.contains_key(key) {
            self.values.remove(key.name());
            true
        } else {
            false
        }
    }

    /// Removes the value under a name, whatever its type; true when one was removed. Not in .NET.
    pub fn remove_named(&mut self, name: &str) -> bool {
        self.values.remove(name).is_some()
    }

    /// Whether any value is stored under a name (the .NET `Contains(string)`).
    pub fn contains(&self, name: &str) -> bool {
        self.values.contains_key(name)
    }

    /// Whether a value of the key's type is stored under its name (the .NET `Contains<T>`).
    pub fn contains_key<T: Any>(&self, key: &ValueKey<T>) -> bool {
        self.try_get(key).is_some()
    }

    /// Removes every value.
    pub fn clear(&mut self) {
        self.values.clear();
    }

    /// The number of values.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether the bag is empty.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Every name, sorted.
    pub fn keys(&self) -> Vec<String> {
        self.values.keys().cloned().collect()
    }

    /// The Rust type name of the value under a name (`"i32"`, `"alloc::string::String"`), for a
    /// developer's save that writes the bag out. Not in .NET.
    pub fn type_name_of(&self, name: &str) -> Option<&'static str> {
        self.values.get(name).map(|e| e.0.type_name())
    }

    /// Every value as `(name, value)`, sorted by name; `downcast_ref` reads a value of a known
    /// type (the .NET `ToDictionary`).
    pub fn iter(&self) -> impl Iterator<Item = (&str, &dyn Any)> {
        self.values.iter().map(|(k, e)| (k.as_str(), e.as_any()))
    }

    /// A copy of the bag (the .NET `Clone`; the same as `Clone::clone`).
    pub fn clone_bag(&self) -> TypedValueBag {
        self.clone()
    }

    /// Copies every value of `incoming` into this bag; a name already here is replaced only when
    /// `overwrite_existing` is true (the .NET `MergeFrom`).
    pub fn merge_from(&mut self, incoming: &TypedValueBag, overwrite_existing: bool) {
        for (name, entry) in &incoming.values {
            if overwrite_existing || !self.values.contains_key(name) {
                self.values.insert(name.clone(), entry.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HP: ValueKey<i32> = ValueKey::from_static("hp");
    const NAME: ValueKey<String> = ValueKey::from_static("name");

    #[derive(Clone, Debug, PartialEq)]
    struct Loot {
        gold: u32,
        items: Vec<String>,
    }

    #[test]
    fn set_get_and_try_get_read_back_the_stored_type() {
        let mut bag = TypedValueBag::new();
        assert_eq!(bag.get(&HP, -1), -1);
        assert!(bag.try_get(&HP).is_none());
        bag.set(&HP, 10);
        bag.set(&NAME, "Ishtar Gate".to_string());
        assert_eq!(bag.get(&HP, 0), 10);
        assert_eq!(bag.try_get(&NAME).map(String::as_str), Some("Ishtar Gate"));
        assert_eq!(bag.get_or_default(&ValueKey::<f64>::new("missing")), 0.0);
        assert_eq!(bag.len(), 2);
    }

    #[test]
    fn a_key_of_another_type_does_not_read_the_value() {
        let mut bag = TypedValueBag::new();
        bag.set(&HP, 10);
        let wrong: ValueKey<f32> = ValueKey::new("hp");
        assert!(bag.try_get(&wrong).is_none());
        assert_eq!(bag.get(&wrong, 2.5), 2.5);
        assert!(bag.contains("hp"));
        assert!(!bag.contains_key(&wrong));
        assert!(!bag.remove(&wrong));
        assert!(bag.contains_key(&HP));
    }

    #[test]
    fn setting_a_name_with_another_type_replaces_it() {
        let mut bag = TypedValueBag::new();
        bag.set(&HP, 10);
        bag.set(&ValueKey::<String>::new("hp"), "ten".to_string());
        assert!(bag.try_get(&HP).is_none());
        assert_eq!(bag.len(), 1);
        assert_eq!(bag.type_name_of("hp"), Some(std::any::type_name::<String>()));
    }

    #[test]
    fn remove_clear_and_try_get_mut() {
        let mut bag = TypedValueBag::new();
        bag.set(&HP, 1);
        *bag.try_get_mut(&HP).unwrap() += 41;
        assert_eq!(bag.get(&HP, 0), 42);
        assert!(bag.remove(&HP));
        assert!(!bag.remove(&HP));
        bag.set(&HP, 1);
        assert!(bag.remove_named("hp"));
        assert!(!bag.remove_named("hp"));
        bag.set(&HP, 1);
        bag.set(&NAME, String::new());
        bag.clear();
        assert!(bag.is_empty());
        assert!(bag.keys().is_empty());
    }

    #[test]
    fn clone_is_deep_and_independent() {
        let loot: ValueKey<Loot> = ValueKey::new("loot");
        let mut bag = TypedValueBag::new();
        bag.set(&loot, Loot { gold: 5, items: vec!["lamp".into()] });
        let copy = bag.clone_bag();
        bag.try_get_mut(&loot).unwrap().items.push("tablet".into());
        assert_eq!(copy.try_get(&loot).unwrap().items, vec!["lamp".to_string()]);
        assert_eq!(bag.try_get(&loot).unwrap().items.len(), 2);
    }

    #[test]
    fn merge_from_keeps_or_overwrites() {
        let mut a = TypedValueBag::new();
        a.set(&HP, 1);
        let mut b = TypedValueBag::new();
        b.set(&HP, 2);
        b.set(&NAME, "b".to_string());
        let mut keep = a.clone();
        keep.merge_from(&b, false);
        assert_eq!(keep.get(&HP, 0), 1);
        assert_eq!(keep.get(&NAME, String::new()), "b");
        a.merge_from(&b, true);
        assert_eq!(a.get(&HP, 0), 2);
    }

    #[test]
    fn keys_are_sorted_and_debug_shows_values() {
        let mut bag = TypedValueBag::new();
        bag.set(&ValueKey::<u8>::new("zeta"), 1);
        bag.set(&ValueKey::<u8>::new("alpha"), 2);
        assert_eq!(bag.keys(), vec!["alpha".to_string(), "zeta".to_string()]);
        let shown = format!("{bag:?}");
        assert!(shown.contains("alpha") && shown.contains('2'));
        assert_eq!(format!("{HP:?}"), "ValueKey<i32>(\"hp\")");
        assert_eq!(HP, ValueKey::new("hp"));
    }

    #[test]
    fn public_api_round_trip_rebuilds_the_bag() {
        let mut bag = TypedValueBag::new();
        bag.set(&HP, 7);
        bag.set(&NAME, "Inanna".to_string());
        bag.set(&ValueKey::<f64>::new("speed"), 1.5);
        // A developer's own save: read every entry through the public API ...
        let mut saved: Vec<(String, String)> = Vec::new();
        for (name, value) in bag.iter() {
            let text = if let Some(v) = value.downcast_ref::<i32>() {
                format!("i32:{v}")
            } else if let Some(v) = value.downcast_ref::<String>() {
                format!("str:{v}")
            } else if let Some(v) = value.downcast_ref::<f64>() {
                format!("f64:{v}")
            } else {
                panic!("unexpected type {}", bag.type_name_of(name).unwrap());
            };
            saved.push((name.to_string(), text));
        }
        // ... and set it back into a fresh bag with keys made at run time.
        let mut restored = TypedValueBag::new();
        for (name, text) in saved {
            let (kind, value) = text.split_once(':').unwrap();
            match kind {
                "i32" => restored.set(&ValueKey::<i32>::new(name), value.parse().unwrap()),
                "str" => restored.set(&ValueKey::<String>::new(name), value.to_string()),
                _ => restored.set(&ValueKey::<f64>::new(name), value.parse().unwrap()),
            }
        }
        assert_eq!(restored.keys(), bag.keys());
        assert_eq!(restored.get(&HP, 0), 7);
        assert_eq!(restored.get(&NAME, String::new()), "Inanna");
        assert_eq!(restored.get(&ValueKey::<f64>::new("speed"), 0.0), 1.5);
        assert_eq!(format!("{restored:?}"), format!("{bag:?}"));
    }
}
