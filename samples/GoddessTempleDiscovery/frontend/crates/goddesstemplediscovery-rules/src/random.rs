//! The randomness of a game, behind one small trait.
//!
//! The engine draws every shuffle and every die from the ONE [`RulesRandom`] it owns. Only
//! [`RulesRandom::next_u64`] and [`RulesRandom::state_fingerprint`] must be written; every other
//! method has a default built on `next_u64`. A source that decides its outcomes up front (a
//! deck-and-dice library whose decks are shuffled once and whose dice are rolled before they are
//! shown) overrides [`RulesRandom::shuffle_order`] and [`RulesRandom::roll_die`] to hand the
//! engine the order and the faces it decided; the [`ShuffledDeck`] and [`DieRoll`] arguments say
//! which deck and which die the engine is asking about.
//!
//! [`GameRandom`] is the default source: the desktop game's xorshift64* generator, seeded through
//! SplitMix64. [`SubtractiveRandom`] is the generator behind the seeded `System.Random` of the
//! desktop game's computer teams, for the jitter [`crate::brains::ComputerBrain`] adds.

use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU32, Ordering};

/// Which deck the engine is shuffling, so that a source backed by real decks can tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShuffledDeck {
    /// The seat order at setup (the "deck" is the seat indices of the setup, 0 upward).
    SeatOrder,
    /// The top third of the Site deck (the shallowest cards), shuffled on its own.
    SiteDeckTopBand,
    /// The middle third of the Site deck, shuffled on its own.
    SiteDeckMiddleBand,
    /// The bottom third of the Site deck (the deepest cards), shuffled on its own.
    SiteDeckBottomBand,
    /// The Tablet deck at setup.
    TabletDeck,
    /// The spent and discarded Tablets, reshuffled into a new Tablet deck when it runs out.
    TabletReshuffle,
    /// The Expedition deck at setup.
    ExpeditionDeck,
    /// The Favor deck at setup.
    FavorDeck,
    /// The drawn Favors, reshuffled into a new Favor deck when it runs out.
    FavorReshuffle,
}

/// Which die the engine is rolling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DieRoll {
    /// The die's index in the turn's dice (0 and 1, and 2 for an extra die).
    pub die_index: usize,
    /// True when one kept die is re-rolled (the re-roll season), false for a roll of the turn.
    pub is_reroll: bool,
}

/// A source of randomness for the rules. See the [module documentation](self).
pub trait RulesRandom {
    /// The next 64 random bits. Every default method draws from this.
    fn next_u64(&mut self) -> u64;

    /// A number that changes whenever the source's state changes, for
    /// [`crate::engine::GameEngine::state_hash`] (the generator's own state is part of the hash, so
    /// two games that agree on everything else but not on what comes next do not hash alike).
    fn state_fingerprint(&self) -> u64;

    /// A whole number from 0 to `max_exclusive - 1`: `next_u64() % max_exclusive`.
    ///
    /// # Panics
    ///
    /// When `max_exclusive` is 0.
    fn next_below(&mut self, max_exclusive: usize) -> usize {
        assert!(max_exclusive > 0, "max_exclusive must be positive");
        (self.next_u64() % max_exclusive as u64) as usize
    }

    /// A number in `[0, 1)`, from the top 53 bits of [`next_u64`](Self::next_u64).
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// One six-sided die, 1 to 6: `next_below(6) + 1`.
    fn roll_die(&mut self, roll: DieRoll) -> i32 {
        let _ = roll;
        self.next_below(6) as i32 + 1
    }

    /// The sort key of one Discovery when the Site deck is built: the cards are put in order of
    /// tier and, within a tier, of this key (one key is drawn per card, in catalog order).
    fn order_key(&mut self) -> u64 {
        self.next_u64()
    }

    /// The new order of a deck of `len` cards: a list holding each of `0..len` once, where entry
    /// `k` is the index (in the deck's present order) of the card that goes to position `k`.
    ///
    /// The default is the Fisher-Yates shuffle the desktop game uses: for `i` from `len - 1` down
    /// to 1, swap position `i` with position `next_below(i + 1)`.
    fn shuffle_order(&mut self, len: usize, deck: ShuffledDeck) -> Vec<usize> {
        let _ = deck;
        let mut order: Vec<usize> = (0..len).collect();
        for i in (1..len).rev() {
            let j = self.next_below(i + 1);
            order.swap(i, j);
        }

        order
    }
}

/// Puts `items` into the order a [`RulesRandom::shuffle_order`] returned.
///
/// # Panics
///
/// When `order` is not a permutation of `0..items.len()`: a source that returns anything else is
/// broken, and dealing from it would lose or repeat cards.
pub(crate) fn shuffle_with<T>(
    random: &mut dyn RulesRandom,
    items: &mut Vec<T>,
    deck: ShuffledDeck,
) {
    let len = items.len();
    let order = random.shuffle_order(len, deck);
    assert_eq!(
        order.len(),
        len,
        "shuffle_order returned {} entries for a deck of {len}",
        order.len()
    );
    let mut seen = vec![false; len];
    for &i in &order {
        assert!(
            i < len && !seen[i],
            "shuffle_order did not return a permutation of 0..{len}"
        );
        seen[i] = true;
    }

    let mut slots: Vec<Option<T>> = items.drain(..).map(Some).collect();
    for i in order {
        items.push(slots[i].take().expect("each index appears once"));
    }
}

const ZERO_SEED_REPLACEMENT: u64 = 0x9E37_79B9_7F4A_7C15;

/// The desktop game's generator: xorshift64*, its state seeded through SplitMix64 from a 32-bit
/// seed. Small, fast and the same on every machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRandom {
    state: u64,
}

impl GameRandom {
    /// A generator for a seed (the seed's 32 bits, unsigned, mixed through SplitMix64; a mixed
    /// value of 0, which xorshift cannot leave, is replaced by a fixed constant).
    pub fn new(seed: i32) -> GameRandom {
        let mixed = split_mix(seed as u32 as u64);
        GameRandom {
            state: if mixed == 0 {
                ZERO_SEED_REPLACEMENT
            } else {
                mixed
            },
        }
    }

    /// The generator's state.
    pub fn state(&self) -> u64 {
        self.state
    }
}

impl RulesRandom for GameRandom {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn state_fingerprint(&self) -> u64 {
        self.state
    }
}

fn split_mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

const MSEED: i32 = 161_803_398;

/// The subtractive generator (Knuth's, as in Numerical Recipes) that the desktop game's seeded
/// `System.Random(int)` uses. Its [`next_f64`](RulesRandom::next_f64) and
/// [`next_below`](RulesRandom::next_below) follow that class's `NextDouble()` and `Next(int)`
/// draw for draw, so a computer team handed `SubtractiveRandom::new(seed)` adds the same jitter as
/// the desktop game's computer team handed `new Random(seed)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtractiveRandom {
    seeds: [i32; 56],
    next: usize,
    next_p: usize,
}

impl SubtractiveRandom {
    /// A generator for a seed (any 32-bit value; a negative seed counts as its absolute value).
    pub fn new(seed: i32) -> SubtractiveRandom {
        let mut seeds = [0i32; 56];
        let subtraction = if seed == i32::MIN {
            i32::MAX
        } else {
            seed.abs()
        };
        let mut mj = MSEED - subtraction;
        seeds[55] = mj;
        let mut mk = 1i32;
        let mut ii = 0usize;
        for _ in 1..55 {
            ii += 21;
            if ii >= 55 {
                ii -= 55;
            }

            seeds[ii] = mk;
            mk = mj - mk;
            if mk < 0 {
                mk += i32::MAX;
            }

            mj = seeds[ii];
        }

        for _ in 1..5 {
            for i in 1..56 {
                let mut n = i + 30;
                if n >= 55 {
                    n -= 55;
                }

                seeds[i] = seeds[i].wrapping_sub(seeds[1 + n]);
                if seeds[i] < 0 {
                    seeds[i] += i32::MAX;
                }
            }
        }

        SubtractiveRandom {
            seeds,
            next: 0,
            next_p: 21,
        }
    }

    fn internal_sample(&mut self) -> i32 {
        let mut next = self.next + 1;
        if next >= 56 {
            next = 1;
        }

        let mut next_p = self.next_p + 1;
        if next_p >= 56 {
            next_p = 1;
        }

        let mut value = self.seeds[next].wrapping_sub(self.seeds[next_p]);
        if value == i32::MAX {
            value -= 1;
        }

        if value < 0 {
            value += i32::MAX;
        }

        self.seeds[next] = value;
        self.next = next;
        self.next_p = next_p;
        value
    }

    fn sample(&mut self) -> f64 {
        self.internal_sample() as f64 * (1.0 / i32::MAX as f64)
    }
}

impl RulesRandom for SubtractiveRandom {
    /// 64 bits made of three samples (this generator gives 31 bits a draw).
    fn next_u64(&mut self) -> u64 {
        let a = self.internal_sample() as u64;
        let b = self.internal_sample() as u64;
        let c = self.internal_sample() as u64;
        (a << 33) ^ (b << 2) ^ c
    }

    fn state_fingerprint(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for value in self
            .seeds
            .iter()
            .map(|v| *v as u32 as u64)
            .chain([self.next as u64, self.next_p as u64])
        {
            hash ^= value;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }

        hash
    }

    /// `System.Random.Next(int)`: `(int)(NextDouble() * max_exclusive)`.
    fn next_below(&mut self, max_exclusive: usize) -> usize {
        assert!(max_exclusive > 0, "max_exclusive must be positive");
        (self.sample() * max_exclusive as f64) as usize
    }

    /// `System.Random.NextDouble()`.
    fn next_f64(&mut self) -> f64 {
        self.sample()
    }
}

static FRESH_SEEDS: AtomicU32 = AtomicU32::new(0);

/// A seed for a game started without one. There is no clock here (a browser frontend has no
/// `Instant`), so this mixes a counter of the seeds handed out so far with the standard library's
/// per-process hash keys: different from one call to the next, but not a strong source. A frontend
/// that wants a fresh game on every page load should pass a seed of its own (from the browser's
/// clock, for one) in [`crate::engine::GameSetup::seed`].
pub fn fresh_seed() -> i32 {
    let count = FRESH_SEEDS.fetch_add(1, Ordering::Relaxed);
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u32(count);
    split_mix(hasher.finish() ^ u64::from(count)) as u32 as i32
}
