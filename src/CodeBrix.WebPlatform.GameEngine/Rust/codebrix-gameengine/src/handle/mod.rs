//! Generational handles: [`Handle`] and the slot map that hands them out, [`HandleArena`].
//!
//! Engine objects (sprites, layers, timers, emitters, ...) are referred to by small `Copy`
//! handles instead of shared references. A handle carries the slot's GENERATION, so a handle to a
//! removed object never reaches the object that later takes its slot. Handles are readable
//! ([`Handle::index`], [`Handle::generation`]) and can be rebuilt ([`Handle::from_parts`],
//! [`HandleArena::insert_at`]), so a developer's own save can restore the same ids.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// A handle to an object in a [`HandleArena`]. `M` is a marker type, so that a handle of one kind
/// cannot be passed where another is wanted (see [`crate::ids`]).
pub struct Handle<M> {
    index: u32,
    generation: u32,
    marker: PhantomData<fn() -> M>,
}

impl<M> Handle<M> {
    /// A handle from its slot index and generation (to restore a handle a developer kept).
    pub const fn from_parts(index: u32, generation: u32) -> Handle<M> {
        Handle { index, generation, marker: PhantomData }
    }

    /// The slot index.
    pub const fn index(self) -> u32 {
        self.index
    }

    /// The slot's generation when the handle was made.
    pub const fn generation(self) -> u32 {
        self.generation
    }
}

impl<M> Clone for Handle<M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for Handle<M> {}

impl<M> PartialEq for Handle<M> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.generation == other.generation
    }
}

impl<M> Eq for Handle<M> {}

impl<M> PartialOrd for Handle<M> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<M> Ord for Handle<M> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.index, self.generation).cmp(&(other.index, other.generation))
    }
}

impl<M> Hash for Handle<M> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
        self.generation.hash(state);
    }
}

impl<M> fmt::Debug for Handle<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Handle({}v{})", self.index, self.generation)
    }
}

/// The highest slot index [`HandleArena::insert_at`] accepts (a handle from a developer's own save
/// data is not trusted to be small: beyond this it is refused instead of allocating billions of
/// slots).
pub const MAX_HANDLE_INDEX: u32 = (1 << 24) - 1;

struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

/// A slot map of `T` values addressed by [`Handle<M>`] (`M` defaults to `T`).
pub struct HandleArena<T, M = T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
    len: usize,
    marker: PhantomData<fn() -> M>,
}

impl<T, M> Default for HandleArena<T, M> {
    fn default() -> Self {
        HandleArena { slots: Vec::new(), free: Vec::new(), len: 0, marker: PhantomData }
    }
}

impl<T: fmt::Debug, M> fmt::Debug for HandleArena<T, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<T: Clone, M> Clone for HandleArena<T, M> {
    fn clone(&self) -> Self {
        HandleArena {
            slots: self.slots.iter().map(|s| Slot { generation: s.generation, value: s.value.clone() }).collect(),
            free: self.free.clone(),
            len: self.len,
            marker: PhantomData,
        }
    }
}

/// Two arenas are equal when they hold the same live handles with equal values (free slots and
/// their order do not count).
impl<T: PartialEq, M> PartialEq for HandleArena<T, M> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().zip(other.iter()).all(|(a, b)| a.0 == b.0 && a.1 == b.1)
    }
}

impl<T: Eq, M> Eq for HandleArena<T, M> {}

impl<T, M> HandleArena<T, M> {
    /// An empty arena.
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores a value and returns its new handle (a freed slot is reused with a newer generation).
    pub fn insert(&mut self, value: T) -> Handle<M> {
        self.len += 1;
        // The free list may hold slots `insert_at` filled since (it is cleaned lazily): skip them.
        while let Some(index) = self.free.pop() {
            let Some(slot) = self.slots.get_mut(index as usize) else { continue };
            if slot.value.is_some() {
                continue;
            }
            slot.value = Some(value);
            return Handle::from_parts(index, slot.generation);
        }
        let index = self.slots.len() as u32;
        self.slots.push(Slot { generation: 0, value: Some(value) });
        Handle::from_parts(index, 0)
    }

    /// Stores a value at exactly the given handle (restoring a handle a developer kept). Whatever
    /// that slot held is replaced and returned. Slots below the index that do not exist yet are
    /// made empty and free. A handle whose index is above [`MAX_HANDLE_INDEX`] is REFUSED: the
    /// value is dropped, the refusal logged as an error, and `None` returned - use
    /// [`try_insert_at`](Self::try_insert_at) to get the error instead. Restoring many handles
    /// costs each one constant time.
    pub fn insert_at(&mut self, handle: Handle<M>, value: T) -> Option<T> {
        match self.try_insert_at(handle, value) {
            Ok(previous) => previous,
            Err(e) => {
                crate::logging::log(crate::logging::LogLevel::Error, &e.to_string());
                None
            }
        }
    }

    /// [`insert_at`](Self::insert_at), with an error for a handle above [`MAX_HANDLE_INDEX`]
    /// (nothing changed). Not in .NET.
    pub fn try_insert_at(&mut self, handle: Handle<M>, value: T) -> Result<Option<T>, crate::error::EngineError> {
        if handle.index > MAX_HANDLE_INDEX {
            return Err(crate::error::EngineError::invalid(format!(
                "the handle index {} is above the highest an arena accepts ({MAX_HANDLE_INDEX})",
                handle.index
            )));
        }
        let index = handle.index as usize;
        while self.slots.len() <= index {
            let new_index = self.slots.len() as u32;
            self.slots.push(Slot { generation: 0, value: None });
            if new_index != handle.index {
                self.free.push(new_index);
            }
        }
        // The slot's free-list entry (if any) is left there and skipped by `insert`; the list is
        // cleaned when it holds many such entries.
        if self.free.len() > 2 * self.slots.len().max(16) {
            self.compact_free_list();
        }
        let slot = &mut self.slots[index];
        slot.generation = handle.generation;
        let previous = slot.value.replace(value);
        if previous.is_none() {
            self.len += 1;
        }
        Ok(previous)
    }

    fn compact_free_list(&mut self) {
        let slots = &self.slots;
        let mut seen = vec![false; slots.len()];
        self.free.retain(|&i| {
            let keep = slots.get(i as usize).is_some_and(|s| s.value.is_none()) && !seen[i as usize];
            if keep {
                seen[i as usize] = true;
            }
            keep
        });
    }

    /// The value of a live handle.
    pub fn get(&self, handle: Handle<M>) -> Option<&T> {
        self.slots
            .get(handle.index as usize)
            .filter(|slot| slot.generation == handle.generation)
            .and_then(|slot| slot.value.as_ref())
    }

    /// The value of a live handle, to change it.
    pub fn get_mut(&mut self, handle: Handle<M>) -> Option<&mut T> {
        self.slots
            .get_mut(handle.index as usize)
            .filter(|slot| slot.generation == handle.generation)
            .and_then(|slot| slot.value.as_mut())
    }

    /// Whether the handle is live.
    pub fn contains(&self, handle: Handle<M>) -> bool {
        self.get(handle).is_some()
    }

    /// Removes a live handle's value and returns it; the handle (and every copy of it) is dead
    /// from then on.
    pub fn remove(&mut self, handle: Handle<M>) -> Option<T> {
        let slot = self.slots.get_mut(handle.index as usize)?;
        if slot.generation != handle.generation {
            return None;
        }
        let value = slot.value.take()?;
        slot.generation = slot.generation.wrapping_add(1);
        self.free.push(handle.index);
        self.len -= 1;
        Some(value)
    }

    /// The number of live values.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether there are no live values.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Every live handle and value, in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (Handle<M>, &T)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.value.as_ref().map(|v| (Handle::from_parts(i as u32, s.generation), v)))
    }

    /// Every live handle and value, to change them, in slot order.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Handle<M>, &mut T)> {
        self.slots
            .iter_mut()
            .enumerate()
            .filter_map(|(i, s)| {
                let generation = s.generation;
                s.value.as_mut().map(|v| (Handle::from_parts(i as u32, generation), v))
            })
    }

    /// Every live handle, in slot order.
    pub fn handles(&self) -> Vec<Handle<M>> {
        self.iter().map(|(h, _)| h).collect()
    }

    /// Removes every value (every handle given out is dead from then on).
    pub fn clear(&mut self) {
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if slot.value.take().is_some() {
                slot.generation = slot.generation.wrapping_add(1);
                self.free.push(i as u32);
            }
        }
        self.len = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_get_remove() {
        let mut arena: HandleArena<&str> = HandleArena::new();
        let a = arena.insert("a");
        let b = arena.insert("b");
        assert_eq!(arena.get(a), Some(&"a"));
        assert_eq!(arena.len(), 2);
        assert_eq!(arena.remove(a), Some("a"));
        assert_eq!(arena.get(a), None);
        assert_eq!(arena.remove(a), None);
        assert!(arena.contains(b));
        assert_eq!(arena.len(), 1);
    }

    #[test]
    fn a_reused_slot_does_not_answer_the_old_handle() {
        let mut arena: HandleArena<i32> = HandleArena::new();
        let a = arena.insert(1);
        arena.remove(a);
        let c = arena.insert(3);
        assert_eq!(c.index(), a.index());
        assert_ne!(c.generation(), a.generation());
        assert_eq!(arena.get(a), None);
        assert_eq!(arena.get(c), Some(&3));
    }

    #[test]
    fn insert_at_restores_a_known_handle() {
        let mut arena: HandleArena<i32> = HandleArena::new();
        let h = Handle::from_parts(3, 7);
        assert_eq!(arena.insert_at(h, 42), None);
        assert_eq!(arena.get(h), Some(&42));
        assert_eq!(arena.len(), 1);
        let next = arena.insert(1);
        assert!(next.index() < 3);
        assert_eq!(arena.insert_at(h, 43), Some(42));
        assert_eq!(arena.len(), 2);
        let all: Vec<i32> = arena.iter().map(|(_, v)| *v).collect();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn clear_kills_every_handle_and_iter_mut_changes_values() {
        let mut arena: HandleArena<i32> = HandleArena::new();
        let a = arena.insert(1);
        let b = arena.insert(2);
        for (_, v) in arena.iter_mut() {
            *v *= 10;
        }
        assert_eq!(arena.get(b), Some(&20));
        assert_eq!(arena.handles(), vec![a, b]);
        arena.clear();
        assert!(arena.is_empty());
        assert_eq!(arena.get(a), None);
        let c = arena.insert(5);
        assert_eq!(arena.get(c), Some(&5));
        assert!(arena.get_mut(a).is_none());
        let cloned = arena.clone();
        assert_eq!(cloned.get(c), Some(&5));
        assert!(format!("{:?}", c).starts_with("Handle("));
    }

    #[test]
    fn arenas_compare_by_their_live_values() {
        let mut a: HandleArena<i32> = HandleArena::new();
        let mut b: HandleArena<i32> = HandleArena::new();
        let ha = a.insert(1);
        b.insert(1);
        assert_eq!(a, b);
        a.insert(2);
        assert_ne!(a, b);
        a.remove(ha);
        let mut c: HandleArena<i32> = HandleArena::new();
        c.insert_at(Handle::from_parts(1, 0), 2);
        assert_eq!(a.len(), c.len());
        assert_eq!(a, c, "free slots do not count");
    }

    #[test]
    fn a_handle_from_hostile_save_data_is_refused_not_allocated() {
        let mut a: HandleArena<u8> = HandleArena::new();
        assert!(a.try_insert_at(Handle::from_parts(u32::MAX, 0), 1).is_err());
        assert_eq!(a.insert_at(Handle::from_parts(MAX_HANDLE_INDEX + 1, 0), 1), None);
        assert!(a.is_empty());
        assert!(a.slots.is_empty(), "nothing was allocated");
        assert!(a.try_insert_at(Handle::from_parts(MAX_HANDLE_INDEX, 0), 1).is_ok());
    }

    #[test]
    fn restoring_many_handles_keeps_the_free_list_small_and_correct() {
        let mut a: HandleArena<u32> = HandleArena::new();
        let n = 50_000u32;
        // Restored highest first: every slot below is made free, then filled one by one.
        for i in (0..n).rev() {
            a.insert_at(Handle::from_parts(i, 3), i);
        }
        assert_eq!(a.len(), n as usize);
        assert!(a.free.len() <= 2 * a.slots.len().max(16), "stale entries are cleaned: {}", a.free.len());
        // Nothing is free: a new value goes into a new slot, never over a restored one.
        let h = a.insert(7);
        assert_eq!(h.index(), n);
        for i in 0..n {
            assert_eq!(a.get(Handle::from_parts(i, 3)), Some(&i));
        }
        // A freed slot is reused once.
        a.remove(Handle::from_parts(5, 3));
        let r = a.insert(9);
        assert_eq!(r.index(), 5);
        assert_eq!(a.insert(10).index(), n + 1);
    }
}
