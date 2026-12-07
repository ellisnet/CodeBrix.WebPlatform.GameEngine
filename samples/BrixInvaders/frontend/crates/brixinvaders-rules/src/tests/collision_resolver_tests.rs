//! Tests of [`crate::collision_resolver`]: box overlaps and the playfield's bounds.

use crate::{collision_resolver, HitBox, PlayerShip};

#[test]
fn overlaps_matches_box_intersection() {
    assert!(collision_resolver::overlaps(
        HitBox::from_center(0.0, 0.0, 10.0, 10.0),
        HitBox::from_center(4.0, 4.0, 10.0, 10.0)
    ));
}

#[test]
fn overlaps_is_false_for_touching_edges() {
    assert!(!collision_resolver::overlaps(
        HitBox::from_center(0.0, 0.0, 10.0, 10.0),
        HitBox::from_center(0.0, 10.0, 10.0, 10.0)
    ));
}

#[test]
fn is_inside_playfield_accepts_the_player_at_its_extremes() {
    let left = HitBox::from_center(PlayerShip::MIN_X, PlayerShip::LINE_Y, PlayerShip::WIDTH, PlayerShip::HEIGHT);
    let right = HitBox::from_center(PlayerShip::MAX_X, PlayerShip::LINE_Y, PlayerShip::WIDTH, PlayerShip::HEIGHT);
    assert!(collision_resolver::is_inside_playfield(left));
    assert!(collision_resolver::is_inside_playfield(right));
}

#[test]
fn is_inside_playfield_rejects_a_box_past_the_edge() {
    assert!(!collision_resolver::is_inside_playfield(HitBox::from_center(-1.0, 100.0, 10.0, 10.0)));
}

#[test]
fn first_overlap_returns_the_first_overlapping_index() {
    let targets = [
        HitBox::from_center(100.0, 100.0, 10.0, 10.0),
        HitBox::from_center(0.0, 0.0, 10.0, 10.0),
        HitBox::from_center(2.0, 2.0, 10.0, 10.0),
    ];
    assert_eq!(collision_resolver::first_overlap(HitBox::from_center(1.0, 1.0, 4.0, 4.0), &targets), Some(1));
}

#[test]
fn first_overlap_returns_minus_one_when_nothing_overlaps() {
    assert_eq!(
        collision_resolver::first_overlap(
            HitBox::from_center(500.0, 500.0, 4.0, 4.0),
            &[HitBox::from_center(0.0, 0.0, 10.0, 10.0)]
        ),
        None
    );
}
