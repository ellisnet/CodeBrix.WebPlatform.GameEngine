//! Tests of [`crate::sector_rules`]: sector designs, loops and the features each design adds.

use super::support::{assert_near, panics};
use crate::{sector_rules, SectorFeatures};

#[test]
fn design_of_and_loop_of_cycle_every_five_sectors() {
    for (sector, design, loop_index) in [(1, 1, 0), (5, 5, 0), (6, 1, 1), (10, 5, 1), (11, 1, 2), (23, 3, 4)] {
        assert_eq!(sector_rules::design_of(sector), design, "sector {sector}");
        assert_eq!(sector_rules::loop_of(sector), loop_index, "sector {sector}");
    }
}

#[test]
fn design_of_rejects_sector_zero() {
    assert!(panics(|| {
        sector_rules::design_of(0);
    }));
}

#[test]
fn introduced_by_names_each_designs_new_behaviour() {
    let expected = [
        (1, SectorFeatures::UFO),
        (2, SectorFeatures::DIVERS),
        (3, SectorFeatures::SHIELDED | SectorFeatures::METEOR_SHOWERS),
        (4, SectorFeatures::HOMING_MISSILES),
        (5, SectorFeatures::SPLIT_FORMATION),
    ];
    for (design, features) in expected {
        assert_eq!(sector_rules::introduced_by(design), features, "design {design}");
    }
}

#[test]
fn features_of_is_cumulative() {
    assert_eq!(sector_rules::features_of(2), SectorFeatures::UFO | SectorFeatures::DIVERS);
    assert_eq!(
        sector_rules::features_of(5),
        SectorFeatures::UFO
            | SectorFeatures::DIVERS
            | SectorFeatures::SHIELDED
            | SectorFeatures::METEOR_SHOWERS
            | SectorFeatures::HOMING_MISSILES
            | SectorFeatures::SPLIT_FORMATION
    );
    assert_eq!(sector_rules::features_of(6), SectorFeatures::UFO);
}

#[test]
fn name_of_adds_a_roman_numeral_on_loops() {
    for (sector, name) in [(1, "Outer Picket"), (5, "Mothership Gate"), (6, "Outer Picket II"), (12, "Raider Lanes III")] {
        assert_eq!(sector_rules::name_of(sector), name);
    }
}

#[test]
fn briefing_of_mentions_the_loop_after_sector_five() {
    let first = sector_rules::briefing_of(1);
    let looped = sector_rules::briefing_of(6);
    assert!(first.contains("UFO"));
    assert!(looped.starts_with(&first));
    assert!(looped.contains("faster"));
}

#[test]
fn scaling_tightens_on_every_loop() {
    for (sector, interval, speed, boss_health, extra_bolts) in
        [(1, 1.0, 1.0, 1.0, 0), (6, 0.85, 1.1, 1.5, 2), (11, 0.7225, 1.2, 2.0, 4)]
    {
        assert_near(sector_rules::interval_scale(sector), interval, 1e-9);
        assert_near(sector_rules::speed_scale(sector), speed, 1e-9);
        assert_near(sector_rules::boss_health_scale(sector), boss_health, 1e-9);
        assert_eq!(sector_rules::extra_enemy_bolts(sector), extra_bolts);
    }
}

#[test]
fn roman_numeral_converts() {
    for (value, expected) in [(2, "II"), (4, "IV"), (9, "IX"), (14, "XIV")] {
        assert_eq!(sector_rules::roman_numeral(value), expected);
    }
}

#[test]
fn every_design_has_its_name_and_briefing() {
    let names: Vec<String> = (1..=5).map(sector_rules::name_of).collect();
    assert_eq!(names, vec!["Outer Picket", "Raider Lanes", "Aegis Belt", "Missile Reach", "Mothership Gate"]);
    for sector in 1..=10 {
        assert!(!sector_rules::briefing_of(sector).is_empty());
    }
    assert_eq!(sector_rules::briefing_of(7), format!("{}{}", sector_rules::briefing_of(2), sector_rules::LOOP_BRIEFING));
}

#[test]
fn feature_sets_print_their_names_and_test_membership() {
    let features = sector_rules::features_of(3);
    assert!(features.contains(SectorFeatures::METEOR_SHOWERS));
    assert!(!features.contains(SectorFeatures::HOMING_MISSILES));
    assert_eq!(features.bits(), 1 | 2 | 4 | 8);
    assert_eq!(format!("{:?}", SectorFeatures::UFO | SectorFeatures::DIVERS), "SectorFeatures(UFO | DIVERS)");
    assert_eq!(format!("{:?}", SectorFeatures::NONE), "SectorFeatures(NONE)");
    assert!((features & SectorFeatures::SPLIT_FORMATION).is_empty());
}
