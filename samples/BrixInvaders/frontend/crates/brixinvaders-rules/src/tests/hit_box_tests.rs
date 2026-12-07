//! Tests of [`crate::HitBox`]: making boxes and their intersection.

use crate::HitBox;

#[test]
fn from_center_halves_the_size() {
    let hit_box = HitBox::from_center(100.0, 50.0, 40.0, 20.0);
    assert_eq!(hit_box.half_width, 20.0);
    assert_eq!(hit_box.half_height, 10.0);
    assert_eq!(hit_box.left(), 80.0);
    assert_eq!(hit_box.right(), 120.0);
    assert_eq!(hit_box.top(), 40.0);
    assert_eq!(hit_box.bottom(), 60.0);
    assert_eq!(hit_box.width(), 40.0);
    assert_eq!(hit_box.height(), 20.0);
}

#[test]
fn intersects_overlapping_boxes() {
    assert!(HitBox::from_center(0.0, 0.0, 10.0, 10.0).intersects(HitBox::from_center(8.0, 8.0, 10.0, 10.0)));
}

#[test]
fn intersects_is_false_for_boxes_touching_along_an_edge() {
    assert!(!HitBox::from_center(0.0, 0.0, 10.0, 10.0).intersects(HitBox::from_center(10.0, 0.0, 10.0, 10.0)));
}

#[test]
fn intersects_is_false_for_separate_boxes() {
    assert!(!HitBox::from_center(0.0, 0.0, 10.0, 10.0).intersects(HitBox::from_center(0.0, 30.0, 10.0, 10.0)));
}

#[test]
fn intersects_a_contained_box() {
    assert!(HitBox::from_center(0.0, 0.0, 100.0, 100.0).intersects(HitBox::from_center(5.0, 5.0, 2.0, 2.0)));
}

#[test]
fn is_inside_allows_touching_edges() {
    assert!(HitBox::from_center(5.0, 5.0, 10.0, 10.0).is_inside(HitBox::from_center(5.0, 5.0, 10.0, 10.0)));
}

#[test]
fn is_inside_is_false_when_poking_out() {
    assert!(!HitBox::from_center(5.0, 5.0, 12.0, 10.0).is_inside(HitBox::from_center(5.0, 5.0, 10.0, 10.0)));
}

#[test]
fn display_names_centre_and_size() {
    assert_eq!(HitBox::from_center(1.0, 2.0, 4.0, 6.0).to_string(), "HitBox(cx=1, cy=2, w=4, h=6)");
}
