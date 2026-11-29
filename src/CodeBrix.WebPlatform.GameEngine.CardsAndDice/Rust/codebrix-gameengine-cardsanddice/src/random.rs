//! Randomness behind one small trait, and the crate's own seeded generator.
//!
//! EVERY outcome in this crate - a shuffle's order, a die's face - is decided ONCE, at the moment
//! of the logical action, by a [`CardsRandom`]. Animation never draws from it, so the same seed
//! and the same calls give the same game whatever the frame rate, the table's speed or reduced
//! motion.
//!
//! The forms are chosen to adapt directly to a game rules crate's own randomness trait (a shuffle
//! order and a die face, decided by the rules): [`CardsRandom::shuffle_order`] returns a deck's
//! new order as a PERMUTATION (entry `k` is the index, in the present order, of the card that goes
//! to position `k`), and a die's face is a plain index decided before it is shown
//! ([`crate::Die::roll`], [`crate::Die::set_result_index`]). With the same 64-bit seed state,
//! [`SeededRandom`] gives exactly the numbers, shuffles and six-sided rolls of a rules crate whose
//! default generator is xorshift64* seeded through SplitMix64 from a 32-bit seed, drawing
//! `next_u64() % n` and shuffling by Fisher-Yates from the end: see [`SeededRandom::from_i32_seed`].
//!
//! Not in .NET: the .NET add-on uses `System.Random`. A seeded `System.Random` sequence is not
//! reproduced here; a team sharing test cases between the two engines shares the ORDERS and FACES
//! (data), not the generator.

use crate::error::{CardsError, CardsResult};
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

/// A source of randomness for cards and dice. Only [`next_u64`](CardsRandom::next_u64) must be
/// written; the rest have defaults built on it.
pub trait CardsRandom {
    /// The next 64 random bits. Every default method draws from this.
    fn next_u64(&mut self) -> u64;

    /// A whole number from 0 to `max_exclusive - 1`: `next_u64() % max_exclusive`.
    ///
    /// The modulo's bias is below one part in 10^12 for any deck or die size a game uses, so the
    /// Fisher-Yates shuffle built on it is unbiased in practice.
    ///
    /// # Panics
    ///
    /// When `max_exclusive` is 0.
    fn next_below(&mut self, max_exclusive: usize) -> usize {
        assert!(max_exclusive > 0, "max_exclusive must be positive");
        (self.next_u64() % max_exclusive as u64) as usize
    }

    /// A number in `[0, 1)`, from the top 53 bits of [`next_u64`](CardsRandom::next_u64).
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// The new order of `len` cards, as a permutation: entry `k` is the index (in the present
    /// order) of the card that goes to position `k`.
    ///
    /// The default is Fisher-Yates: for `i` from `len - 1` down to 1, swap position `i` with
    /// position `next_below(i + 1)`.
    fn shuffle_order(&mut self, len: usize) -> Vec<usize> {
        let mut order: Vec<usize> = (0..len).collect();
        for i in (1..len).rev() {
            let j = self.next_below(i + 1);
            order.swap(i, j);
        }

        order
    }

    /// The face index of a die with `face_count` equally likely faces: `next_below(face_count)`.
    ///
    /// # Panics
    ///
    /// When `face_count` is 0.
    fn roll_face(&mut self, face_count: usize) -> usize {
        self.next_below(face_count)
    }
}

impl<R: CardsRandom + ?Sized> CardsRandom for &mut R {
    fn next_u64(&mut self) -> u64 {
        (**self).next_u64()
    }

    fn next_below(&mut self, max_exclusive: usize) -> usize {
        (**self).next_below(max_exclusive)
    }

    fn next_f64(&mut self) -> f64 {
        (**self).next_f64()
    }

    fn shuffle_order(&mut self, len: usize) -> Vec<usize> {
        (**self).shuffle_order(len)
    }

    fn roll_face(&mut self, face_count: usize) -> usize {
        (**self).roll_face(face_count)
    }
}

/// Whether `order` holds each of `0..len` exactly once.
pub fn is_permutation(order: &[usize], len: usize) -> bool {
    if order.len() != len {
        return false;
    }

    let mut seen = vec![false; len];
    for &i in order {
        if i >= len || seen[i] {
            return false;
        }

        seen[i] = true;
    }

    true
}

/// Puts `items` into the order `order` gives (entry `k` = the index of the item that goes to
/// position `k`). Refused, with `items` unchanged, when `order` is not a permutation of
/// `0..items.len()`.
pub fn apply_order<T>(items: &mut Vec<T>, order: &[usize]) -> CardsResult<()> {
    if !is_permutation(order, items.len()) {
        return Err(CardsError::invalid(format!(
            "the order is not a permutation of 0..{}",
            items.len()
        )));
    }

    let mut slots: Vec<Option<T>> = items.drain(..).map(Some).collect();
    for &i in order {
        items.push(slots[i].take().expect("each index appears once"));
    }

    Ok(())
}

const ZERO_STATE_REPLACEMENT: u64 = 0x9E37_79B9_7F4A_7C15;

/// The crate's seeded generator: xorshift64*, its state seeded through SplitMix64. Small, fast,
/// and the same on every machine and in WebAssembly. Not for gambling security.
///
/// Its whole state is one `u64`, readable and settable ([`state`](SeededRandom::state),
/// [`set_state`](SeededRandom::set_state)), so a developer's own save can put a game back exactly.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SeededRandom {
    state: u64,
}

impl SeededRandom {
    /// A generator for a seed (mixed through SplitMix64; a mixed value of 0, which xorshift cannot
    /// leave, is replaced by a fixed constant).
    pub fn new(seed: u64) -> SeededRandom {
        let mut random = SeededRandom { state: 0 };
        random.set_state(split_mix(seed));
        random
    }

    /// A generator for a 32-bit seed, taken as its 32 bits unsigned (then mixed as
    /// [`new`](SeededRandom::new) does): the state a rules crate's xorshift64* generator seeded
    /// the same way starts from, so both give the same numbers, shuffle orders and die rolls.
    pub fn from_i32_seed(seed: i32) -> SeededRandom {
        SeededRandom::new(seed as u32 as u64)
    }

    /// A generator with a seed made up now (see [`fresh_seed`]). A game started this way does not
    /// replay; pass a seed for one that must.
    pub fn fresh() -> SeededRandom {
        SeededRandom::new(fresh_seed())
    }

    /// A generator for an optional seed: [`new`](SeededRandom::new) for `Some`, [`fresh`](SeededRandom::fresh) for `None`.
    pub fn from_seed(seed: Option<u64>) -> SeededRandom {
        seed.map(SeededRandom::new)
            .unwrap_or_else(SeededRandom::fresh)
    }

    /// The generator's whole state.
    pub fn state(&self) -> u64 {
        self.state
    }

    /// Sets the generator's whole state (as read with [`state`](SeededRandom::state)). A state of
    /// 0, which xorshift cannot leave, is replaced by the same fixed constant [`new`](SeededRandom::new) uses.
    pub fn set_state(&mut self, state: u64) {
        self.state = if state == 0 {
            ZERO_STATE_REPLACEMENT
        } else {
            state
        };
    }
}

impl CardsRandom for SeededRandom {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

fn split_mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

static FRESH_SEEDS: AtomicU64 = AtomicU64::new(0);

/// A seed for a generator started without one. There is no clock in this crate (time comes from
/// the frame), so this mixes a counter of the seeds handed out so far with the standard library's
/// hash keys: different from one call to the next, but not a strong source (in WebAssembly the
/// hash keys may be fixed, so the first seed of a page load can repeat between loads). A frontend
/// that wants a different game on every load passes a seed of its own, from the browser's clock
/// for one.
pub fn fresh_seed() -> u64 {
    let count = FRESH_SEEDS.fetch_add(1, Ordering::Relaxed);
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u64(count);
    split_mix(hasher.finish() ^ count)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rules crate's xorshift64* generator with a SplitMix64-mixed 32-bit seed, written out again
    /// here so the test proves the two give the same draws.
    struct ReferenceGameRandom {
        state: u64,
    }

    impl ReferenceGameRandom {
        fn new(seed: i32) -> ReferenceGameRandom {
            let mixed = split_mix(seed as u32 as u64);
            ReferenceGameRandom {
                state: if mixed == 0 {
                    ZERO_STATE_REPLACEMENT
                } else {
                    mixed
                },
            }
        }

        fn next_u64(&mut self) -> u64 {
            let mut x = self.state;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.state = x;
            x.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
    }

    #[test]
    fn same_seed_gives_the_same_sequence() {
        let mut a = SeededRandom::new(42);
        let mut b = SeededRandom::new(42);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }

        assert_ne!(
            SeededRandom::new(1).next_u64(),
            SeededRandom::new(2).next_u64()
        );
    }

    #[test]
    fn from_i32_seed_matches_the_rules_crate_generator_draw_for_draw() {
        for seed in [0, 1, -1, 77, i32::MIN, i32::MAX] {
            let mut ours = SeededRandom::from_i32_seed(seed);
            let mut reference = ReferenceGameRandom::new(seed);
            for _ in 0..200 {
                assert_eq!(ours.next_u64(), reference.next_u64());
            }
        }
    }

    #[test]
    fn state_round_trips_through_the_public_api() {
        let mut a = SeededRandom::new(9);
        a.next_u64();
        let mut b = SeededRandom::new(0);
        b.set_state(a.state());
        assert_eq!(a, b);
        assert_eq!(a.next_u64(), b.next_u64());
        let mut zero = SeededRandom::new(1);
        zero.set_state(0);
        assert_eq!(zero.state(), ZERO_STATE_REPLACEMENT);
        zero.next_u64();
        assert_ne!(zero.state(), 0);
    }

    #[test]
    fn shuffle_order_is_a_permutation_for_every_length() {
        let mut random = SeededRandom::new(5);
        for len in [0usize, 1, 2, 3, 52, 78, 200] {
            let order = random.shuffle_order(len);
            assert!(is_permutation(&order, len), "len {len}");
        }
    }

    #[test]
    fn shuffle_is_roughly_uniform_over_three_cards() {
        let mut random = SeededRandom::new(123);
        let mut counts = std::collections::HashMap::new();
        for _ in 0..60_000 {
            *counts.entry(random.shuffle_order(3)).or_insert(0) += 1;
        }

        assert_eq!(counts.len(), 6);
        for (order, count) in counts {
            assert!((9_000..11_000).contains(&count), "{order:?}: {count}");
        }
    }

    #[test]
    fn next_below_and_next_f64_stay_in_range() {
        let mut random = SeededRandom::new(8);
        for _ in 0..10_000 {
            assert!(random.next_below(7) < 7);
            let f = random.next_f64();
            assert!((0.0..1.0).contains(&f));
            assert!(random.roll_face(20) < 20);
        }
    }

    #[test]
    #[should_panic(expected = "max_exclusive must be positive")]
    fn next_below_zero_panics() {
        SeededRandom::new(1).next_below(0);
    }

    #[test]
    fn apply_order_moves_items_and_refuses_a_bad_order() {
        let mut items = vec!['a', 'b', 'c', 'd'];
        apply_order(&mut items, &[3, 0, 2, 1]).unwrap();
        assert_eq!(items, vec!['d', 'a', 'c', 'b']);
        assert!(apply_order(&mut items, &[0, 0, 1, 2]).is_err());
        assert!(apply_order(&mut items, &[0, 1, 2]).is_err());
        assert!(apply_order(&mut items, &[0, 1, 2, 4]).is_err());
        assert_eq!(items, vec!['d', 'a', 'c', 'b']);
    }

    #[test]
    fn a_mutable_reference_is_a_source_too() {
        let mut a = SeededRandom::new(3);
        let mut b = SeededRandom::new(3);
        let by_ref: &mut SeededRandom = &mut a;
        assert_eq!(by_ref.shuffle_order(10), b.shuffle_order(10));
        let dynamic: &mut dyn CardsRandom = &mut a;
        assert_eq!(dynamic.roll_face(6), b.roll_face(6));
    }

    /// The shape of a rules crate's randomness trait: the rules ask for a deck's new order and a
    /// die's value, and a source backed by real decks and dice answers with what it decided.
    trait RulesLike {
        fn shuffle_order(&mut self, len: usize) -> Vec<usize>;
        fn roll_die(&mut self) -> i32;
    }

    struct DecidedHere {
        world: crate::cards::CardWorld,
        deck: crate::cards::DeckId,
        die: crate::dice::Die,
        dice_random: SeededRandom,
    }

    impl RulesLike for DecidedHere {
        fn shuffle_order(&mut self, len: usize) -> Vec<usize> {
            assert_eq!(self.world.deck(self.deck).unwrap().cards().len(), len);
            self.world.shuffle_deck(self.deck).unwrap()
        }

        fn roll_die(&mut self) -> i32 {
            self.die.roll(&mut self.dice_random);
            self.die.result().unwrap().value
        }
    }

    #[test]
    fn a_rules_source_adapts_directly_and_matches_the_reference_generator() {
        let mut world = crate::cards::CardWorld::new();
        let definitions = (0..20)
            .map(|i| crate::cards::CardDefinition::new(format!("k{i}"), "n", "f.svg").unwrap());
        let deck = world
            .create_deck(definitions, crate::cards::DeckOptions::default())
            .unwrap();
        world.deck_mut(deck).unwrap().random = SeededRandom::from_i32_seed(99);
        let mut source = DecidedHere {
            world,
            deck,
            die: crate::dice::Die::d6(),
            dice_random: SeededRandom::from_i32_seed(99),
        };
        // The reference: the rules crate's own default methods over the same generator.
        let mut reference = SeededRandom::from_i32_seed(99);
        assert_eq!(source.shuffle_order(20), reference.shuffle_order(20));
        let mut dice_reference = SeededRandom::from_i32_seed(99);
        for _ in 0..50 {
            assert_eq!(source.roll_die(), dice_reference.next_below(6) as i32 + 1);
        }
    }

    #[test]
    fn fresh_seeds_differ_between_calls() {
        assert_ne!(fresh_seed(), fresh_seed());
        let _ = SeededRandom::from_seed(None);
        assert_eq!(SeededRandom::from_seed(Some(4)), SeededRandom::new(4));
    }
}
