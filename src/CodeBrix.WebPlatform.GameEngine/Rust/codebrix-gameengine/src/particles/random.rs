//! [`SeededRandom`]: the small, seeded, reproducible random generator of the visual subsystems
//! (particles, the earthquake effect, light flicker). Not in .NET (which uses `System.Random`).
//!
//! It is SplitMix64: fast, good enough for visuals, and its whole state is one `u64` that is
//! readable and settable, so a developer's own save can restore a stream exactly. It is NOT for
//! anything that must be unpredictable (no cryptography).

/// A seeded random generator. The same seed always gives the same numbers on every platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeededRandom {
    state: u64,
}

impl Default for SeededRandom {
    fn default() -> Self {
        SeededRandom::new(0x00C0_DEB1_2E5E_ED00)
    }
}

impl SeededRandom {
    /// A generator from a seed.
    pub const fn new(seed: u64) -> SeededRandom {
        SeededRandom { state: seed }
    }

    /// A generator from a 32-bit seed (the .NET `int? randomSeed` form).
    pub fn from_i32(seed: i32) -> SeededRandom {
        SeededRandom::new(seed as i64 as u64 ^ 0x9E37_79B9_7F4A_7C15)
    }

    /// The whole state (to save).
    pub fn state(&self) -> u64 {
        self.state
    }

    /// Sets the whole state (to restore).
    pub fn set_state(&mut self, state: u64) {
        self.state = state;
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0.0..1.0`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// A number in `0.0..1.0`.
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 * (1.0 / (1u32 << 24) as f32)
    }

    /// A number between `min` and `max` (either order; equal bounds give that value; a bound that
    /// is not finite gives the other bound, or 0).
    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        let (min, max) = sanitize_range(min, max);
        let t = self.next_f32();
        min + (max - min) * t
    }

    /// A whole number in `0..count` (0 when `count` is 0).
    pub fn below(&mut self, count: u32) -> u32 {
        if count == 0 {
            0
        } else {
            (self.next_u64() % count as u64) as u32
        }
    }

    /// A standard normal number (mean 0, standard deviation 1), by Box-Muller.
    pub fn gaussian(&mut self) -> f32 {
        let u1 = self.next_f64().max(1e-12);
        let u2 = self.next_f64();
        ((-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()) as f32
    }

    /// A number between `min` and `max` drawn from a normal curve centred on the middle with a
    /// standard deviation of `std_dev01` times the half-width, clamped to the range.
    pub fn gaussian_range(&mut self, min: f32, max: f32, std_dev01: f32) -> f32 {
        let (min, max) = sanitize_range(min, max);
        let half = (max - min) * 0.5;
        let middle = min + half;
        let sd = if std_dev01.is_finite() { std_dev01.max(0.0) } else { 0.0 };
        (middle + self.gaussian() * sd * half).clamp(min, max)
    }
}

fn sanitize_range(a: f32, b: f32) -> (f32, f32) {
    let a2 = if a.is_finite() { a } else if b.is_finite() { b } else { 0.0 };
    let b2 = if b.is_finite() { b } else { a2 };
    if a2 <= b2 {
        (a2, b2)
    } else {
        (b2, a2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_numbers() {
        let mut a = SeededRandom::new(42);
        let mut b = SeededRandom::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        assert_ne!(SeededRandom::new(1).next_u64(), SeededRandom::new(2).next_u64());
        assert_eq!(SeededRandom::from_i32(7), SeededRandom::from_i32(7));
    }

    #[test]
    fn ranges_stay_inside_their_bounds() {
        let mut r = SeededRandom::default();
        for _ in 0..10_000 {
            let f = r.next_f32();
            assert!((0.0..1.0).contains(&f));
            let d = r.next_f64();
            assert!((0.0..1.0).contains(&d));
            let v = r.range(5.0, -5.0);
            assert!((-5.0..=5.0).contains(&v));
            let g = r.gaussian_range(10.0, 20.0, 0.45);
            assert!((10.0..=20.0).contains(&g));
            assert!(r.below(3) < 3);
        }
        assert_eq!(r.range(3.0, 3.0), 3.0);
        assert_eq!(r.range(f32::NAN, 2.0), 2.0);
        assert_eq!(r.range(f32::NAN, f32::INFINITY), 0.0);
        assert_eq!(r.below(0), 0);
        assert_eq!(r.gaussian_range(1.0, 3.0, 0.0), 2.0);
    }

    #[test]
    fn gaussian_is_centred() {
        let mut r = SeededRandom::new(9);
        let n = 20_000;
        let mean: f32 = (0..n).map(|_| r.gaussian()).sum::<f32>() / n as f32;
        assert!(mean.abs() < 0.05, "{mean}");
    }

    #[test]
    fn state_round_trip_continues_the_stream() {
        let mut a = SeededRandom::new(5);
        a.next_u64();
        let mut b = SeededRandom::new(0);
        b.set_state(a.state());
        assert_eq!(a.next_u64(), b.next_u64());
    }
}
