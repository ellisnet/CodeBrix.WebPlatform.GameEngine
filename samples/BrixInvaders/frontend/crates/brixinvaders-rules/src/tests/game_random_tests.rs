//! Tests of [`crate::GameRandom`] and [`crate::IdSource`]: seeded sequences, ranges and ids.

use std::collections::BTreeSet;

use super::support::panics;
use crate::{GameRandom, IdSource, RandomSource};

fn draw<T>(count: usize, mut next: impl FnMut() -> T) -> Vec<T> {
    (0..count).map(|_| next()).collect()
}

#[test]
fn same_seed_gives_the_same_sequence() {
    let mut a = GameRandom::new(1234);
    let mut b = GameRandom::new(1234);
    let first = draw(1000, || a.next_u64());
    let second = draw(1000, || b.next_u64());
    assert_eq!(first, second);
}

#[test]
fn different_seeds_give_different_sequences() {
    let mut a = GameRandom::new(1);
    let mut b = GameRandom::new(2);
    let first = draw(100, || a.next_u64());
    let second = draw(100, || b.next_u64());
    let differing = first.iter().zip(&second).filter(|(x, y)| x != y).count();
    assert!(differing > 95, "only {differing} values differ");
}

#[test]
fn seed_zero_still_produces_values() {
    let mut random = GameRandom::new(0);
    let first = random.next_u64();
    let second = random.next_u64();
    assert_ne!(first, 0);
    assert_ne!(second, first);
    assert_eq!(random.seed(), 0);
}

#[test]
fn next_double_stays_in_zero_to_one() {
    let mut random = GameRandom::new(99);
    let values = draw(10_000, || random.next_double());
    assert!(values.iter().all(|v| *v >= 0.0));
    assert!(values.iter().all(|v| *v < 1.0));
}

#[test]
fn next_stays_in_range_and_hits_every_value() {
    let mut random = GameRandom::new(5);
    let values: BTreeSet<i32> = draw(5000, || random.next_int_in(3, 10)).into_iter().collect();
    assert_eq!(values.into_iter().collect::<Vec<_>>(), vec![3, 4, 5, 6, 7, 8, 9]);
}

#[test]
fn next_rejects_a_non_positive_bound() {
    let mut random = GameRandom::new(5);
    assert!(panics(|| {
        random.next_int(0);
    }));
}

#[test]
fn chance_zero_and_hundred_are_certain() {
    let mut random = GameRandom::new(8);
    let never = draw(1000, || random.chance(0.0));
    let always = draw(1000, || random.chance(100.0));
    assert!(never.iter().all(|v| !v));
    assert!(always.iter().all(|v| *v));
}

#[test]
fn next_double_range_overload_scales() {
    let mut random = GameRandom::new(3);
    let values = draw(1000, || random.next_double_in(16.0, 24.0));
    assert!(values.iter().all(|v| *v >= 16.0));
    assert!(values.iter().all(|v| *v < 24.0));
}

#[test]
fn negative_seeds_work_and_differ_from_their_positive_twins() {
    let mut negative = GameRandom::new(-7);
    let mut positive = GameRandom::new(7);
    assert_eq!(negative.seed(), -7);
    assert_ne!(negative.next_u64(), positive.next_u64());
}

#[test]
fn a_cloned_generator_continues_the_same_sequence() {
    let mut original = GameRandom::new(42);
    original.next_u64();
    let mut copy = original.clone();
    assert_eq!(draw(50, || original.next_u64()), draw(50, || copy.next_u64()));
}

/// A source that plays back fixed values, to show the trait's provided draws.
struct Scripted(Vec<u64>, usize);

impl RandomSource for Scripted {
    fn next_u64(&mut self) -> u64 {
        let value = self.0[self.1 % self.0.len()];
        self.1 += 1;
        value
    }
}

#[test]
fn the_provided_draws_are_built_on_next_u64_alone() {
    let mut source = Scripted(vec![0, u64::MAX, 7], 0);
    assert_eq!(source.next_double(), 0.0);
    assert!(source.next_double() < 1.0);
    assert_eq!(source.next_int(5), 2);
    assert_eq!(source.next_int_in(10, 12), 10);
    assert!(source.chance(100.0));
    assert!(!source.chance(0.0));
}

#[test]
fn id_sources_count_from_one() {
    let mut ids = IdSource::new();
    assert_eq!(ids.last(), 0);
    assert_eq!(ids.next_id(), 1);
    assert_eq!(ids.next_id(), 2);
    assert_eq!(ids.last(), 2);
}
