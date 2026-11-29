//! Randomness: the [`RandomSource`] trait every draw goes through, and the crate's own seeded
//! generator, [`GameRandom`].
//!
//! A game owns ONE source, so a seed and an input script reproduce the game exactly. The provided
//! methods of the trait turn raw 64-bit values into the numbers the rules need; a replacement
//! source (a recorded sequence, a different generator) only has to supply
//! [`RandomSource::next_u64`].

/// A source of pseudo-random 64-bit values, with the derived draws the rules use.
pub trait RandomSource {
    /// Returns the next raw 64-bit value.
    fn next_u64(&mut self) -> u64;

    /// Returns a value in `[0, 1)` (the top 53 bits of the next raw value).
    fn next_double(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }

    /// Returns a value in `[min, max)`.
    fn next_double_in(&mut self, min: f64, max: f64) -> f64 {
        min + (self.next_double() * (max - min))
    }

    /// Returns an integer in `[0, max_exclusive)`.
    ///
    /// # Panics
    ///
    /// When `max_exclusive` is not positive.
    fn next_int(&mut self, max_exclusive: i32) -> i32 {
        assert!(max_exclusive > 0, "next_int: the bound must be positive, was {max_exclusive}");
        (self.next_u64() % max_exclusive as u64) as i32
    }

    /// Returns an integer in `[min_inclusive, max_exclusive)`.
    ///
    /// # Panics
    ///
    /// When `max_exclusive` is not greater than `min_inclusive`.
    fn next_int_in(&mut self, min_inclusive: i32, max_exclusive: i32) -> i32 {
        min_inclusive + self.next_int(max_exclusive - min_inclusive)
    }

    /// Returns true with the given chance in percent (0..100). Always makes one draw.
    fn chance(&mut self, percent: f64) -> bool {
        self.next_double() * 100.0 < percent
    }
}

/// Seed 0 would leave the generator stuck at zero; it is replaced by this constant.
const ZERO_SEED_REPLACEMENT: u64 = 0x9E37_79B9_7F4A_7C15;

/// A small, seedable xorshift64* generator, seeded through SplitMix64. It depends on nothing
/// outside this crate, so a seed gives the same sequence on every build target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameRandom {
    seed: i32,
    state: u64,
}

impl GameRandom {
    /// Creates a generator from a seed. Any seed works, 0 included.
    pub fn new(seed: i32) -> Self {
        let mixed = split_mix(u64::from(seed as u32));
        Self { seed, state: if mixed == 0 { ZERO_SEED_REPLACEMENT } else { mixed } }
    }

    /// The seed this generator was created with.
    pub fn seed(&self) -> i32 {
        self.seed
    }
}

impl RandomSource for GameRandom {
    fn next_u64(&mut self) -> u64 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

fn split_mix(value: u64) -> u64 {
    let mut value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
