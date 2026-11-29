use crate::cards::depth_tiers;
use crate::content::upper_invariant;

#[test]
fn every_tier_has_a_short_capitalized_name() {
    for tier in depth_tiers::SHALLOWEST..=depth_tiers::DEEPEST {
        let name = depth_tiers::short_name(tier);
        assert!(!name.trim().is_empty());
        assert_eq!(name, upper_invariant(name));
        assert!(name.chars().count() <= depth_tiers::name(tier).chars().count());
        assert!(name.chars().count() <= 20);
    }

    assert_eq!(depth_tiers::short_name(3), "KASSITE / OLD BAB.");
    assert_eq!(depth_tiers::short_name(9), "DEEP SOUNDING");
}

#[test]
#[should_panic]
fn a_short_name_outside_the_tiers_is_refused() {
    depth_tiers::short_name(0);
}

#[test]
fn the_tiers_carry_the_design_numbers() {
    let dig: Vec<i32> = (1..=9).map(depth_tiers::dig_number).collect();
    let points: Vec<i32> = (1..=9).map(depth_tiers::points).collect();
    assert_eq!(dig, [3, 4, 5, 6, 7, 8, 9, 10, 11]);
    assert_eq!(points, [1, 1, 2, 2, 3, 3, 4, 5, 6]);
    assert_eq!(depth_tiers::name(6), "Jemdet Nasr, Level III");
}
